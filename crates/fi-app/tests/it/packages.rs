//! What the packages say of the program is true of it.

use std::collections::BTreeSet;
use std::path::Path;

use fi_app::paths::notices_of;
use fi_decode::EXTENSIONS;

fn packaging(file: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging");
    std::fs::read_to_string(folder.join(file)).unwrap()
}

#[test]
fn notices_are_found_where_each_package_puts_them() {
    for (program, notices) in [
        ("fauste.exe", "licenses/THIRD-PARTY.html"),
        (
            "bin/fauste",
            "share/doc/fauste-audio-inspector/THIRD-PARTY.html",
        ),
        (
            "Contents/MacOS/fauste",
            "Contents/Resources/licenses/THIRD-PARTY.html",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (program, notices) = (dir.path().join(program), dir.path().join(notices));
        assert_eq!(notices_of(&program), None);
        for file in [&program, &notices] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let found = notices_of(&program).expect("they are there");
        assert_eq!(
            found.canonicalize().unwrap(),
            notices.canonicalize().unwrap()
        );
    }
}

/// Files with these are listed only to say that they are not supported.
const NOT_READ: &[&str] = &["tta", "tak", "wma", "mpc", "mp2", "mka", "w64", "rf64"];

#[test]
fn the_installer_offers_the_files_that_are_read() {
    let source = packaging("windows/main.wxs");
    let offered: BTreeSet<&str> = source
        .split("Name='.")
        .skip(1)
        .filter_map(|rest| rest.split('\'').next())
        .collect();
    let read = EXTENSIONS.iter().filter(|name| !NOT_READ.contains(name));
    assert_eq!(offered, read.copied().collect());
}

#[test]
fn no_package_takes_over_a_kind_of_file() {
    let entry = packaging("linux/com.sanchezfauste.FausteAudioInspector.desktop");
    let types = entry.lines().find(|line| line.starts_with("MimeType="));
    let types = types.unwrap().trim_start_matches("MimeType=").split(';');
    // Some desktops open folders with whatever says that it can.
    for kind in types.filter(|kind| !kind.is_empty()) {
        assert!(kind.starts_with("audio/"), "{kind}");
    }
    let installer = packaging("windows/main.wxs");
    assert!(!installer.contains("ProgId"), "a kind of file was taken");
    assert!(!packaging("macos/Info.plist").contains("CFBundleDocumentTypes"));
}
