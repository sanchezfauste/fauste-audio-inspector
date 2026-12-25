//! What the papers of each folder say, one line for each. For checking the
//! reader against local discs: `album <folders with tracks>`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use fi_album::{AlbumTrack, album};
use fi_analysis::analyze;
use fi_decode::find_audio;

fn main() {
    let cancel = AtomicBool::new(false);
    for folder in std::env::args_os().skip(1).map(PathBuf::from) {
        let files = find_audio(std::slice::from_ref(&folder)).files;
        let analysed = |path: PathBuf| {
            let report = analyze(&path, &AtomicBool::new(false)).ok().flatten();
            AlbumTrack {
                is_kept: false,
                path,
                report: report.map(Arc::new),
            }
        };
        let tracks: Vec<AlbumTrack> = files.into_iter().map(analysed).collect();
        let Some(album) = album(&folder, &tracks, &cancel) else {
            continue;
        };
        println!("{} tracks, {:?}", tracks.len(), album.coherence.odd);
        for paper in album.papers {
            let kind = paper.path.extension().unwrap_or_default().to_string_lossy();
            println!("   {kind}: {:?}", paper.result);
        }
    }
}
