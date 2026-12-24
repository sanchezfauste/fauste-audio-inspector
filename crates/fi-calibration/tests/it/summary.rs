use fi_calibration::{interval, summary};

/// Results with a header; each row is album, variant, level.
fn results(rows: &[(u32, &str, &str)]) -> String {
    let mut text = "set\tclass\talbum\ttrack\tvariant\tthresholds\tstatus\theadline\tlossy_origin\tupsampled\tbits\n".to_owned();
    for (n, (album, variant, level)) in rows.iter().enumerate() {
        let status = if *level == "error" { "error" } else { "ok" };
        text += &format!(
            "tuning\tverified\t{album}\t{n}\t{variant}\t1\t{status}\t{level}\t{level}\tNotAssessed\t16/16\n"
        );
    }
    text
}

#[test]
fn a_share_matches_a_count_by_hand() {
    let text = results(&[
        (2, "original", "NoIndications"),
        (2, "original", "NoIndications"),
        (4, "original", "Suspicious"),
        (4, "original", "NoIndications"),
        (2, "mp3-128", "AlmostCertain"),
    ]);
    let table = summary(&text);
    let row = table.lines().find(|l| l.contains("| original |")).unwrap();
    assert!(row.contains("| 4 | 2 |"), "{row}");
    assert!(row.contains("1 (25 %)"), "{row}");
    let row = table.lines().find(|l| l.contains("| mp3-128 |")).unwrap();
    assert!(row.contains("1 (100 %)"), "{row}");
}

#[test]
fn tracks_of_one_album_do_not_narrow_the_interval() {
    // Half of the albums show it in every track: more tracks add nothing.
    let few: Vec<(u32, u32)> = (0..8)
        .map(|a| (if a % 2 == 0 { 2 } else { 0 }, 2))
        .collect();
    let many: Vec<(u32, u32)> = few.iter().map(|(k, n)| (k * 50, n * 50)).collect();
    let (few, many) = (interval(&few), interval(&many));
    assert_eq!(few, many);
    assert!(many.0 < 0.3 && many.1 > 0.7, "{many:?}");
}

#[test]
fn zero_of_many_tracks_still_has_an_upper_limit() {
    let (low, high) = interval(&[(0, 13); 5]);
    assert_eq!(low, 0.0);
    assert!((high - 0.451).abs() < 0.001, "{high}");
    let (low, high) = interval(&[(13, 13); 5]);
    assert!((low - 0.549).abs() < 0.001, "{low}");
    assert_eq!(high, 1.0);
}

#[test]
fn errors_are_counted_apart() {
    let text = results(&[(2, "mp3-128", "error"), (2, "mp3-128", "Suspicious")]);
    let table = summary(&text);
    let row = table.lines().find(|l| l.contains("| mp3-128 |")).unwrap();
    assert!(row.contains("| 1 | 1 |"), "{row}");
    assert!(row.trim_end().ends_with("| 1 |"), "{row}");
}

#[test]
fn padding_shows_in_the_overall_result() {
    let mut text = results(&[(2, "padded-24", "NoIndications")]);
    text = text.replacen("ok\tNoIndications", "ok\tSuspicious", 1);
    let table = summary(&text);
    let headline = table.split("\n### ").find(|t| t.starts_with("headline"));
    let row = headline
        .unwrap()
        .lines()
        .find(|l| l.contains("| padded-24 |"));
    assert!(row.unwrap().contains("| 0 (0 %) | 1 (100 %) |"), "{row:?}");
}

#[test]
fn a_question_that_does_not_apply_is_left_out() {
    // The rate of these files cannot have been raised.
    let table = summary(&results(&[(2, "mp3-128", "Suspicious")]));
    assert!(!table.contains("### upsampled"), "{table}");
    assert!(table.contains("### lossy_origin"), "{table}");
}

#[test]
fn one_exception_does_not_narrow_the_interval() {
    let (low, high) = interval(&[(1, 13), (0, 12), (0, 12), (0, 12), (0, 12)]);
    assert_eq!(low, 0.0);
    assert!(high >= 0.45, "{high}");
    let (low, high) = interval(&[(12, 13), (12, 12), (12, 12), (12, 12), (12, 12)]);
    assert!(low <= 0.55, "{low}");
    assert_eq!(high, 1.0);
}

#[test]
fn versions_of_the_thresholds_are_not_mixed() {
    let old = results(&[(2, "original", "Suspicious")]);
    let new = results(&[(2, "original", "NoIndications")]).replace("\t1\tok", "\t2\tok");
    let both = old + new.split_once('\n').unwrap().1;
    let table = summary(&both);
    let rows: Vec<&str> = table
        .split("\n### ")
        .filter(|t| t.starts_with("lossy_origin"))
        .collect();
    assert_eq!(rows.len(), 2, "{table}");
    assert!(rows[0].contains("thresholds 1") && rows[0].contains("| original | 1 | 1 |"));
    assert!(rows[1].contains("thresholds 2") && rows[1].contains("| original | 1 | 1 |"));
}
