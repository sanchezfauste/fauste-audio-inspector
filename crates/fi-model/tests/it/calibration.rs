use fi_model::CALIBRATION;

#[test]
fn the_counts_shown_are_those_published() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/technical/calibration.md"
    );
    let document = std::fs::read_to_string(path).unwrap();
    let held_out = document.split("#### Lossy origin, held-out set").nth(1);
    let row = held_out
        .unwrap()
        .lines()
        .find(|line| line.starts_with("| original |"))
        .unwrap();
    let cells: Vec<u32> = row
        .split('|')
        .skip(2)
        .take(4)
        .map(|cell| cell.split_whitespace().next().unwrap().parse().unwrap())
        .collect();
    let c = CALIBRATION;
    let shown = [
        c.genuine_tracks,
        c.genuine_albums,
        c.lossy_almost_certain,
        c.lossy_suspicious,
    ];
    assert_eq!(cells, shown);
}
