//! From results to tables.

use std::collections::BTreeMap;

/// Draws of the bootstrap.
const DRAWS: usize = 10_000;

/// The results of one album: how often each level came out.
#[derive(Default)]
struct Row {
    /// By album: tracks at each level, in the order of `LEVELS`, then all.
    albums: BTreeMap<u32, ([u32; 4], u32)>,
    errors: u32,
}

impl Row {
    /// Whether any track got an answer.
    fn is_assessed(&self) -> bool {
        let answered = |([a, b, c, _], _): &([u32; 4], u32)| a + b + c > 0;
        self.albums.values().any(answered)
    }
}

/// Set, class, version of the thresholds and question of a table.
type Key = (String, String, String, &'static str);

const LEVELS: [&str; 4] = [
    "AlmostCertain",
    "Suspicious",
    "NoIndications",
    "NotAssessed",
];

/// Markdown tables of the overall result, lossy origin and upsampling, by
/// set, class and version of the thresholds, with 95 % intervals for "suspicious or more". Versions that
/// a question does not apply to are left out.
pub fn summary(results: &str) -> String {
    let mut lines = results.lines();
    let columns: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let mut tables: BTreeMap<Key, Vec<(String, Row)>> = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let get = |name: &str| {
            let at = columns.iter().position(|c| *c == name);
            at.and_then(|at| fields.get(at))
                .copied()
                .unwrap_or_default()
        };
        for question in ["headline", "lossy_origin", "upsampled"] {
            let [set, class, version] = ["set", "class", "thresholds"].map(|c| get(c).to_owned());
            let key = (set, class, version, question);
            let rows = tables.entry(key).or_default();
            let variant = get("variant");
            let at = rows.iter().position(|(name, _)| name == variant);
            let at = at.unwrap_or_else(|| {
                rows.push((variant.to_owned(), Row::default()));
                rows.len() - 1
            });
            let Some((_, row)) = rows.get_mut(at) else {
                continue;
            };
            if get("status") != "ok" {
                row.errors += 1;
                continue;
            }
            let (levels, all) = row
                .albums
                .entry(get("album").parse().unwrap_or(0))
                .or_default();
            let level = LEVELS.iter().position(|l| get(question).starts_with(l));
            if let Some(count) = level.and_then(|l| levels.get_mut(l)) {
                *count += 1;
            }
            *all += 1;
        }
    }
    tables
        .iter_mut()
        .map(|((set, class, version, question), rows)| {
            rows.retain(|(_, row)| row.errors > 0 || row.is_assessed());
            rows.sort_by_key(|(name, _)| order(name));
            if rows.is_empty() {
                return String::new();
            }
            table(
                &format!("{question}, {class}, {set} set, thresholds {version}"),
                rows,
            )
        })
        .collect()
}

/// The order of `Variant::all`.
fn order(name: &str) -> usize {
    let all = crate::Variant::all();
    let at = all.iter().position(|variant| variant.name() == name);
    at.unwrap_or(all.len())
}

fn table(title: &str, rows: &[(String, Row)]) -> String {
    let mut out = format!(
        "\n### {title}\n\n\
         | Version | Tracks | Albums | Almost certain | Suspicious | No indications | Not assessed | Suspicious or more, 95 % interval | Errors |\n\
         |---|---|---|---|---|---|---|---|---|\n"
    );
    for (name, row) in rows {
        let tracks: u32 = row.albums.values().map(|(_, all)| all).sum();
        let cells: Vec<String> = (0..LEVELS.len())
            .map(|level| {
                let level = |levels: &[u32; 4]| levels.get(level).copied().unwrap_or(0);
                let count: u32 = row.albums.values().map(|(levels, _)| level(levels)).sum();
                format!("{count} ({} %)", percent(count, tracks))
            })
            .collect();
        let found: Vec<(u32, u32)> = row
            .albums
            .values()
            .map(|([certain, suspicious, ..], all)| (certain + suspicious, *all))
            .collect();
        let (low, high) = interval(&found);
        out += &format!(
            "| {name} | {tracks} | {} | {} | {:.0} to {:.0} % | {} |\n",
            row.albums.len(),
            cells.join(" | "),
            100.0 * low,
            100.0 * high,
            row.errors
        );
    }
    out
}

fn percent(count: u32, all: u32) -> u32 {
    (100.0 * f64::from(count) / f64::from(all.max(1))).round() as u32
}

/// A 95 % interval for a share, from how many tracks of each album show it.
/// The tracks of an album are alike, so albums are what is drawn again.
pub fn interval(albums: &[(u32, u32)]) -> (f64, f64) {
    let count = albums.len();
    let found: u32 = albums.iter().map(|(k, _)| k).sum();
    let all: u32 = albums.iter().map(|(_, n)| n).sum();
    if all == 0 {
        return (0.0, 1.0);
    }
    // Where every album agrees, drawing again shows no spread. What they
    // agree on can still fail in the next album: this is the exact limit
    // for that many. One exception must not look safer than none, so the
    // interval always reaches at least that far.
    let unseen = 1.0 - 0.05f64.powf(1.0 / count as f64);
    if found == 0 {
        return (0.0, unseen);
    }
    if found == all {
        return (1.0 - unseen, 1.0);
    }
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize % count
    };
    let mut shares: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let picked = (0..count).filter_map(|_| albums.get(draw()));
            let (k, n) = picked.fold((0, 0), |(k, n), album| (k + album.0, n + album.1));
            f64::from(k) / f64::from(n.max(1))
        })
        .collect();
    shares.sort_by(f64::total_cmp);
    let at = |share: f64| {
        let index = (share * (DRAWS - 1) as f64).round() as usize;
        shares.get(index).copied().unwrap_or(0.0)
    };
    (at(0.025).min(1.0 - unseen), at(0.975).max(unseen))
}
