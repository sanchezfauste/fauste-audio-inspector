//! Times the spectrogram of some files.

fn main() {
    for path in std::env::args_os().skip(1) {
        let start = std::time::Instant::now();
        let done = fi_analysis::spectrogram(path.as_ref(), None, &false.into());
        match done {
            Ok(done) => {
                let columns = done.map_or(0, |done| done.columns());
                println!("{columns} columns in {:.2?}", start.elapsed());
            }
            Err(error) => println!("{error}"),
        }
    }
}
