//! How long a large collection takes to come back:
//! `cargo run --release -p fi-app --example large -- <new folder> [tracks]`

use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use fi_app::cache::Cache;
use fi_app::filter::Filter;
use fi_app::library::Library;
use fi_app::session::Session;

const ALBUM: usize = 12;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let Some(folder) = args.next() else {
        eprintln!("large <new folder> [tracks]");
        return Ok(());
    };
    let tracks = args.next().and_then(|n| n.to_str()?.parse().ok());
    let tracks: usize = tracks.unwrap_or(10_000);
    let folder = Path::new(&folder);
    std::fs::create_dir(folder)?;
    let music = folder.join("music");
    let wav = wav();
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    for n in 0..tracks {
        let album = music.join(format!("Album {}", n / ALBUM));
        std::fs::create_dir_all(&album)?;
        let mut file = std::fs::File::create(album.join(format!("{n}.wav")))?;
        std::io::Write::write_all(&mut file, &wav)?;
        file.set_modified(hour_ago)?;
    }
    let mut library = Library::default();
    library.added.push(music);
    for turn in ["first", "second"] {
        let cache = Cache::new(folder.join("cache"));
        let mut session = Session::new(None, || {})?.with_cache(Some(cache));
        let start = Instant::now();
        session.restore(library.clone());
        let (mut longest, mut at) = (Duration::ZERO, 0);
        let is_busy = |session: &Session| {
            let progress = session.progress();
            let last = session
                .tracks()
                .last()
                .and_then(|track| track.path.parent());
            let looked = last.is_some_and(|folder| session.album(folder).is_some());
            progress.listing || progress.done < progress.all || !looked
        };
        while is_busy(&session) {
            let frame = Instant::now();
            session.update();
            if session.revision() != at {
                at = session.revision();
                Filter::default().pick(&session);
            }
            longest = longest.max(frame.elapsed());
            std::thread::sleep(Duration::from_millis(16));
        }
        println!(
            "{turn}: {} tracks in {:.1} s, the longest frame {:.0} ms",
            session.tracks().len(),
            start.elapsed().as_secs_f32(),
            longest.as_secs_f32() * 1000.0
        );
    }
    Ok(())
}

/// Half a second of noise at 44.1 kHz, so that the first turn is short.
fn wav() -> Vec<u8> {
    let mut state = 1u32;
    let data: Vec<u8> = (0..22_050 * 4)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0\x44\xac\0\0\x10\xb1\x02\0\x04\0\x10\0data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}
