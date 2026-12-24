//! `fauste-inspect`: examines audio files from the command line (spec §7).

use std::collections::{BTreeMap, HashMap};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use fi_album::{AlbumTrack, album, is_whole};
use fi_analysis::{JobResult, Pool};
use fi_decode::{Found, OpenError, find_audio};
use fi_model::Headline;
use fi_text::{Evidence, Explanation, LOCALES, Texts, Value, choose, is_known};

/// The width names are padded to, at most.
const NAME_WIDTH: usize = 48;

fn main() -> ExitCode {
    let system = sys_locale::get_locale();
    let wanted = wanted_language();
    let texts = Texts::new(choose(wanted.as_deref(), system.as_deref()));
    if let Some(tag) = wanted.filter(|tag| !is_known(tag)) {
        let tag = Value::Text(printable(&tag));
        let values = [("tag", tag), ("languages", languages())];
        eprintln!("{}", texts.get("cli-unknown-language", &values));
    }
    // Wrong arguments end here, with code 2.
    let args = command(&texts).get_matches();
    let paths: Vec<PathBuf> = args
        .get_many::<PathBuf>("paths")
        .unwrap_or_default()
        .cloned()
        .collect();
    let mut found = find_audio(&paths);
    let unreadable = std::mem::take(&mut found.unreadable);
    if found.files.is_empty() && unreadable.is_empty() {
        eprintln!("{}", texts.get("cli-no-audio", &[]));
        return ExitCode::from(2);
    }
    let mut screen = Screen {
        out: io::stdout().lock(),
        texts: &texts,
        why: args.get_flag("why"),
        root: <[PathBuf; 1]>::try_from(paths).ok().map(|[path]| path),
        width: 0,
        code: 0,
    };
    // A closed pipe, as with `| head`, is a quiet end.
    match screen.run(found, unreadable, &args) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {}
        Err(error) => {
            eprintln!("{error}");
            screen.code = 2;
        }
    }
    ExitCode::from(screen.code)
}

/// `--lang` before the arguments are parsed, because the help is translated
/// too.
fn wanted_language() -> Option<String> {
    let args: Vec<String> = std::env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .take_while(|arg| arg != "--")
        .collect();
    let mut found = None;
    for (n, arg) in args.iter().enumerate() {
        if arg == "--lang" {
            found = args.get(n + 1).cloned();
        } else if let Some(tag) = arg.strip_prefix("--lang=") {
            found = Some(tag.to_owned());
        }
    }
    found
}

fn languages() -> Value {
    let tags: Vec<&str> = LOCALES.iter().map(|locale| locale.tag).collect();
    Value::Text(tags.join(", "))
}

fn command(texts: &Texts) -> Command {
    let text = |message| texts.get(message, &[]);
    Command::new("fauste-inspect")
        .version(env!("CARGO_PKG_VERSION"))
        .about(text("cli-about"))
        .after_help(text("cli-exit-codes"))
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("paths")
                .value_name("PATH")
                .help(text("cli-paths"))
                .value_parser(value_parser!(PathBuf))
                .num_args(1..)
                .required(true),
        )
        .arg(
            Arg::new("why")
                .long("why")
                .help(text("cli-why"))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("lang")
                .long("lang")
                .value_name("TAG")
                .help(texts.get("cli-lang", &[("languages", languages())])),
        )
        .arg(
            Arg::new("jobs")
                .long("jobs")
                .value_name("N")
                .help(text("cli-jobs"))
                .value_parser(value_parser!(u16).range(1..=256)),
        )
        .arg(
            Arg::new("help")
                .long("help")
                .short('h')
                .help(text("cli-help"))
                .action(ArgAction::Help),
        )
        .arg(
            Arg::new("version")
                .long("version")
                .short('V')
                .help(text("cli-version"))
                .action(ArgAction::Version),
        )
}

struct Screen<'a, W: Write> {
    out: W,
    texts: &'a Texts,
    why: bool,
    /// The only path that was named, if there was one.
    root: Option<PathBuf>,
    /// Of the column with the names.
    width: usize,
    /// The exit code: the highest that any file asks for.
    code: u8,
}

impl<W: Write> Screen<'_, W> {
    fn run(
        &mut self,
        found: Found,
        unreadable: Vec<(PathBuf, io::Error)>,
        args: &ArgMatches,
    ) -> io::Result<()> {
        let files = found.files;
        let names: Vec<String> = files.iter().map(|file| self.name(file)).collect();
        let longest = names.iter().map(|name| name.chars().count()).max();
        self.width = longest.unwrap_or(0).min(NAME_WIDTH);
        for (path, error) in unreadable {
            self.failure(&clean(&path), &self.texts.error(&OpenError::Io(error)))?;
        }

        let pool = Pool::new(args.get_one::<u16>("jobs").map(|n| usize::from(*n)))?;
        let (sender, results) = channel();
        for (n, file) in files.iter().cloned().enumerate() {
            let sender = sender.clone();
            pool.submit(file, move |result| {
                // Nobody listens any more when the screen has ended.
                let _ = sender.send((n, result));
            });
        }
        drop(sender);

        let mut folders = Folders::new(&files);
        // Each result waits for those before it in the list.
        let mut waiting = BTreeMap::new();
        let mut names = names.iter().enumerate();
        let mut next = names.next();
        for (n, result) in results {
            waiting.insert(n, result);
            while let Some((n, name)) = next {
                let Some(result) = waiting.remove(&n) else {
                    break;
                };
                self.show(name, &result)?;
                if let Some((folder, tracks)) = files.get(n).and_then(|f| folders.add(f, result)) {
                    self.album(&folder, &tracks)?;
                }
                next = names.next();
            }
        }
        Ok(())
    }

    /// The path inside the folder that was named, or the name of the file.
    /// With several, all of the path, so that they can be told apart.
    fn name(&self, file: &Path) -> String {
        let Some(root) = &self.root else {
            return clean(file);
        };
        let inside = file.strip_prefix(root).unwrap_or(file);
        // The path of a file inside itself is empty.
        let is_file = inside.as_os_str().is_empty();
        clean(if is_file {
            file.file_name().map_or(file, Path::new)
        } else {
            inside
        })
    }

    fn show(&mut self, name: &str, result: &JobResult) -> io::Result<()> {
        let report = match result {
            JobResult::Report(report) => report,
            JobResult::NotOpened(error) => return self.failure(name, &self.texts.error(error)),
            JobResult::Crashed | JobResult::Cancelled => {
                return self.failure(name, &self.texts.get("error-crashed", &[]));
            }
        };
        let explanation = self.texts.explain(report);
        let integrity = self.texts.integrity(report);
        self.line(name, &explanation.headline, &integrity)?;
        let found = match report.headline {
            Headline::Damaged | Headline::AlmostCertain | Headline::Suspicious => true,
            Headline::NotAssessed | Headline::NoIndications => false,
        };
        if found {
            self.code = self.code.max(1);
        }
        if self.why {
            self.explain(&explanation)?;
        } else if report.headline != Headline::NoIndications {
            self.list(&explanation.summary)?;
            let evidence = explanation.evidence.iter();
            self.list(evidence.map(|e| &e.text))?;
        }
        if !self.why {
            let listen = explanation.listen.iter();
            self.list(listen.filter(|e| !e.ranges.is_empty()).map(|e| &e.text))?;
        }
        self.out.flush()
    }

    /// What is known of a folder as a whole, once its last track is shown.
    fn album(&mut self, folder: &Path, tracks: &[AlbumTrack]) -> io::Result<()> {
        if !is_whole(folder, tracks) {
            return Ok(());
        }
        let Some(album) = album(folder, tracks, &AtomicBool::new(false)) else {
            return Ok(());
        };
        let explanation = self.texts.explain_album(&album);
        let mastering = self.texts.album_mastering(&album).filter(|_| self.why);
        if explanation.is_none() && mastering.is_none() {
            return Ok(());
        }
        let (headline, lines, notes) = explanation
            .map(|said| (said.headline, said.lines, said.notes))
            .unwrap_or_default();
        if album.differs() {
            self.code = self.code.max(1);
        }
        let name = folder.file_name().map_or(folder, Path::new);
        let name = [("name", Value::Text(clean(name)))];
        self.line(&self.texts.get("cli-folder", &name), &headline, "")?;
        self.list(lines.iter().map(|line| printable(line)))?;
        if self.why {
            self.list(&notes)?;
            self.list(&mastering)?;
            writeln!(self.out)?;
        }
        self.out.flush()
    }

    fn explain(&mut self, explanation: &Explanation) -> io::Result<()> {
        self.list(&explanation.summary)?;
        let texts =
            |found: &[Evidence]| -> Vec<String> { found.iter().map(|e| e.text.clone()).collect() };
        let (evidence, listen) = (texts(&explanation.evidence), texts(&explanation.listen));
        let mastering = texts(&explanation.mastering);
        for (heading, lines) in [
            ("heading-why", &evidence),
            ("heading-alternatives", &explanation.alternatives),
            ("heading-listen", &listen),
            ("heading-mastering", &mastering),
            ("heading-advice", &explanation.advice),
            ("heading-limits", &explanation.limits),
            ("heading-calibration", &explanation.calibration),
        ] {
            if !lines.is_empty() {
                writeln!(self.out, "\n   {}", self.texts.get(heading, &[]))?;
                for line in lines {
                    writeln!(self.out, "   - {line}")?;
                }
            }
        }
        writeln!(self.out)
    }

    fn failure(&mut self, name: &str, reason: &str) -> io::Result<()> {
        self.code = 2;
        self.line(name, &self.texts.get("cli-not-analysed", &[]), "")?;
        self.list([reason])
    }

    fn line(&mut self, name: &str, result: &str, integrity: &str) -> io::Result<()> {
        let width = self.width;
        let line = format!("{name:width$}  {result:32}  {integrity}");
        writeln!(self.out, "{}", line.trim_end())
    }

    fn list(&mut self, lines: impl IntoIterator<Item = impl AsRef<str>>) -> io::Result<()> {
        for line in lines {
            writeln!(self.out, "   {}", line.as_ref())?;
        }
        Ok(())
    }
}

/// The tracks of each folder, until all of them are analysed.
struct Folders(HashMap<PathBuf, (usize, Vec<AlbumTrack>)>);

impl Folders {
    fn new(files: &[PathBuf]) -> Self {
        let mut folders = HashMap::new();
        for file in files {
            let folder = folders.entry(folder_of(file)).or_insert((0, Vec::new()));
            folder.0 += 1;
        }
        Self(folders)
    }

    /// Gives the whole folder with its last track.
    fn add(&mut self, file: &Path, result: JobResult) -> Option<(PathBuf, Vec<AlbumTrack>)> {
        let folder = folder_of(file);
        let (left, tracks) = self.0.get_mut(&folder)?;
        tracks.push(AlbumTrack {
            path: file.to_owned(),
            report: match result {
                JobResult::Report(report) => Some(Arc::from(report)),
                _ => None,
            },
        });
        *left -= 1;
        if *left > 0 {
            return None;
        }
        self.0
            .remove_entry(&folder)
            .map(|(folder, (_, tracks))| (folder, tracks))
    }
}

/// The folder a file is in. That of a name alone is the current one.
fn folder_of(file: &Path) -> PathBuf {
    match file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder.to_owned(),
        _ => PathBuf::from("."),
    }
}

fn clean(path: &Path) -> String {
    printable(&path.to_string_lossy())
}

/// A text that is safe to print: a name can hold sequences that command the
/// terminal, or that turn the text around.
fn printable(text: &str) -> String {
    let harmful = |c: char| {
        c.is_control()
            || matches!(c, '\u{61c}' | '\u{2028}' | '\u{2029}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    text.chars()
        .map(|c| if harmful(c) { '\u{fffd}' } else { c })
        .collect()
}
