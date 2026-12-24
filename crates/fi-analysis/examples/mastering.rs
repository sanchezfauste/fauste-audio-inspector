//! The mastering figures of some files, one line each, by number and not by
//! name: `mastering <files>`.

use fi_analysis::MasteringMeter;
use fi_decode::Decoder;

fn main() {
    let files = std::env::args_os().skip(1);
    for (n, file) in (1..).zip(files) {
        let Ok(mut decoder) = Decoder::open(file.as_ref()) else {
            continue;
        };
        let info = decoder.info().clone();
        let mut meter = MasteringMeter::new(info.sample_rate, info.channels.into());
        while let Some(block) = decoder.next_block() {
            meter.add(block.start, block.samples);
        }
        let m = meter.finish();
        let loudness = m.loudness.map(|l| (l.integrated, l.range));
        println!(
            "{n}\tDR {:?}\tpeak {:?}\ttrue {:?}\t{loudness:?}\tclip {} ({})\tcorr {:?} bal {:?}\tquiet {:?}\toffset {:?}",
            m.dynamic_range,
            m.sample_peak_db,
            m.true_peak.map(|p| p.value),
            m.clipping.total,
            m.clipped_longest,
            m.correlation,
            m.balance_db,
            m.quietest_db,
            m.offset,
        );
    }
}
