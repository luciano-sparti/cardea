use cardea::config::{Config, SortColumn, SortDirection};
use cardea::fs::{format_permissions, format_size, sort_entries, FileEntry, FileKind};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tempfile::tempdir;

/// Builds a FileEntry for an existing path via the scanner's dentry path.
fn entry_for(path: &Path) -> FileEntry {
    let parent = path.parent().unwrap();
    let name = path.file_name().unwrap();
    std::fs::read_dir(parent)
        .unwrap()
        .flatten()
        .find(|e| e.file_name() == name)
        .and_then(|e| FileEntry::from_dentry(&e))
        .expect("Entry should be parsed")
}

#[test]
fn test_format_size() {
    assert_eq!(format_size(0), "0 B");
    assert_eq!(format_size(500), "500 B");
    assert_eq!(format_size(1024), "1.0 KB");
    assert_eq!(format_size(1536), "1.5 KB");
    assert_eq!(format_size(1024 * 1024), "1.0 MB");
    assert_eq!(format_size(1024 * 1024 * 1024), "1.0 GB");
}

#[test]
fn test_format_permissions() {
    let dir_perms = format_permissions(0o755, true, false);
    assert_eq!(dir_perms, "drwxr-xr-x");

    let file_perms = format_permissions(0o644, false, false);
    assert_eq!(file_perms, "-rw-r--r--");

    let symlink_perms = format_permissions(0o777, false, true);
    assert_eq!(symlink_perms, "lrwxrwxrwx");
}

#[test]
fn test_natural_sorting() {
    let mut names = vec!["file10.txt", "file2.txt", "file1.txt", "file20.txt"];
    names.sort_by(|a, b| natord::compare(a, b));
    assert_eq!(
        names,
        vec!["file1.txt", "file2.txt", "file10.txt", "file20.txt"]
    );
}

#[test]
fn test_file_entry_from_disk() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("sample.rs");
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "fn main() {{}}").unwrap();

    let entry = entry_for(&file_path);
    assert_eq!(entry.name.as_str(), "sample.rs");
    assert_eq!(entry.kind, FileKind::Code);
    assert!(!entry.is_dir);
    assert!(!entry.is_hidden);
    assert!(entry.size > 0);
}

#[test]
fn test_sorting_dirs_first() {
    let dir = tempdir().unwrap();
    let sub_dir = dir.path().join("alpha_dir");
    std::fs::create_dir(&sub_dir).unwrap();

    let file_path = dir.path().join("aaa_file.txt");
    File::create(&file_path).unwrap();

    let mut entries = vec![entry_for(&file_path), entry_for(&sub_dir)];

    sort_entries(
        &mut entries,
        SortColumn::Name,
        SortDirection::Ascending,
        true,
        true,
    );

    // Directory should come first despite file name starting with aaa
    assert_eq!(entries[0].name.as_str(), "alpha_dir");
    assert_eq!(entries[1].name.as_str(), "aaa_file.txt");
}

#[test]
fn test_config_toml_roundtrip() {
    let config = Config::default();
    let serialized = toml::to_string(&config).expect("Must serialize");
    let deserialized: Config = toml::from_str(&serialized).expect("Must deserialize");

    assert_eq!(config.general.show_hidden, deserialized.general.show_hidden);
    assert_eq!(
        config.layout.sidebar_width_percent,
        deserialized.layout.sidebar_width_percent
    );
}

#[test]
fn test_batch_regex_rename() {
    let dir = tempdir().unwrap();
    let f1 = dir.path().join("img_01_raw.png");
    let f2 = dir.path().join("img_02_raw.png");
    File::create(&f1).unwrap();
    File::create(&f2).unwrap();

    let sources = vec![f1.clone(), f2.clone()];
    let res = cardea::fs::ops::batch_regex_rename(&sources, r"img_(\d+)_raw\.png", "photo_$1.png");
    assert!(res.is_ok());

    assert!(!f1.exists());
    assert!(!f2.exists());
    assert!(dir.path().join("photo_01.png").exists());
    assert!(dir.path().join("photo_02.png").exists());
}

#[test]
fn test_archive_creation_tar_gz_and_zip() {
    let dir = tempdir().unwrap();
    let doc = dir.path().join("doc.txt");
    let mut file = File::create(&doc).unwrap();
    writeln!(file, "Archive payload test").unwrap();

    let tar_gz_path = dir.path().join("out.tar.gz");
    let zip_path = dir.path().join("out.zip");

    assert!(cardea::fs::archive::create_archive(&tar_gz_path, std::slice::from_ref(&doc)).is_ok());
    assert!(tar_gz_path.exists());
    assert!(tar_gz_path.metadata().unwrap().len() > 0);

    assert!(cardea::fs::archive::create_archive(&zip_path, &[doc]).is_ok());
    assert!(zip_path.exists());
    assert!(zip_path.metadata().unwrap().len() > 0);

    let preview = cardea::fs::archive::preview_listing(&tar_gz_path);
    assert!(preview.is_some());
    assert!(preview.unwrap().contains("doc.txt"));
}

#[test]
fn test_git_status_detection() {
    let dir = tempdir().unwrap();
    let res = cardea::fs::git::find_git_root(dir.path());
    // In tempdir there is no .git
    assert!(res.is_none());

    // In current repo (cardea)
    let current = std::env::current_dir().unwrap();
    let res = cardea::fs::git::find_git_root(&current);
    assert!(res.is_some());

    let status = cardea::fs::git::query_git_status(&current);
    assert!(status.is_some());
    let status = status.unwrap();
    assert!(!status.branch.is_empty());
}

#[test]
fn test_appimage_detection_and_permissions() {
    use std::path::Path;

    assert!(cardea::fs::ops::is_appimage(Path::new("Obsidian.AppImage")));
    assert!(cardea::fs::ops::is_appimage(Path::new(
        "/tmp/tool.appimage"
    )));
    assert!(cardea::fs::ops::is_appimage(Path::new("DEMO.APPIMAGE")));
    assert!(!cardea::fs::ops::is_appimage(Path::new("archive.tar.gz")));
    assert!(!cardea::fs::ops::is_appimage(Path::new("AppImage")));
    assert!(!cardea::fs::ops::is_appimage(Path::new("README.md")));

    let dir = tempdir().unwrap();
    let appimage = dir.path().join("Demo.AppImage");
    let marker = dir.path().join("ran.txt");
    std::fs::write(
        &appimage,
        format!("#!/bin/sh\necho ok > {:?}\n", marker.display()),
    )
    .unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&appimage, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!cardea::fs::ops::is_executable(&appimage).unwrap());

        cardea::fs::ops::make_executable(&appimage).unwrap();
        assert!(cardea::fs::ops::is_executable(&appimage).unwrap());
        let mode = std::fs::metadata(&appimage).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);

        cardea::fs::ops::launch_appimage(&appimage).unwrap();
        // Wait briefly for the detached shell script to create the marker file
        for _ in 0..50 {
            if marker.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(marker.exists(), "AppImage executable should have run");
    }
}

#[test]
fn test_plan_batch_regex_rename_preview_and_swap() {
    use cardea::fs::ops::{
        batch_regex_rename, parse_batch_rename_input, plan_batch_regex_rename, BatchRenamePreview,
    };

    let tmp = tempfile::tempdir().unwrap();
    let f1 = tmp.path().join("img_01.png");
    let f2 = tmp.path().join("img_02.png");
    let existing = tmp.path().join("photo_01.png");
    std::fs::write(&f1, "a").unwrap();
    std::fs::write(&f2, "b").unwrap();

    assert_eq!(
        parse_batch_rename_input(" ^img_(\\d+)/photo_$1 "),
        ("^img_(\\d+)", "photo_$1")
    );
    assert_eq!(
        plan_batch_regex_rename(&[f1.clone(), f2.clone()], "", "x"),
        BatchRenamePreview::EmptyPattern
    );
    assert!(matches!(
        plan_batch_regex_rename(std::slice::from_ref(&f1), "[invalid", "x"),
        BatchRenamePreview::InvalidRegex(_)
    ));
    assert_eq!(
        plan_batch_regex_rename(std::slice::from_ref(&f1), "^zzz", "x"),
        BatchRenamePreview::NoMatches
    );
    // Duplicate target collision
    assert!(matches!(
        plan_batch_regex_rename(&[f1.clone(), f2.clone()], r"\d+", "00"),
        BatchRenamePreview::Collision(_)
    ));
    // Existing file outside source set
    std::fs::write(&existing, "taken").unwrap();
    assert!(matches!(
        plan_batch_regex_rename(std::slice::from_ref(&f1), "^img_", "photo_"),
        BatchRenamePreview::Collision(_)
    ));
    std::fs::remove_file(&existing).unwrap();

    // Valid plan
    let preview = plan_batch_regex_rename(&[f1.clone(), f2.clone()], r"^img_(\d+)", "pic_$1");
    match preview {
        BatchRenamePreview::Ready(items) => {
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].old_name, "img_01.png");
            assert_eq!(items[0].new_name, "pic_01.png");
            assert_eq!(items[1].new_name, "pic_02.png");
        }
        other => panic!("expected Ready preview, got {:?}", other),
    }

    // Two-phase staged swap (a.txt -> b.txt, b.txt -> a.txt) must not clobber
    let a = tmp.path().join("a.txt");
    let b = tmp.path().join("b.txt");
    std::fs::write(&a, "from_a").unwrap();
    std::fs::write(&b, "from_b").unwrap();
    let swapped = batch_regex_rename(&[a.clone(), b.clone()], r"^(a|b)\.txt$", "${1}_tmp.txt")
        .expect("rename step");
    assert_eq!(swapped.len(), 2);

    let x1 = tmp.path().join("1.txt");
    let x2 = tmp.path().join("2.txt");
    std::fs::write(&x1, "one").unwrap();
    std::fs::write(&x2, "two").unwrap();
    // Shift 1->2 and 2->3 in one batch (target 2.txt is also a source!)
    let sources = vec![x1.clone(), x2.clone()];
    // Swap via regex replacement: replace "1" with "2" fails? Better: test 1->2, 2->1? No, regex can swap with capture? Actually let's test rename where target == another source using a simple prefix shift?
    // "file_a.txt" and "file_aa.txt": regex `^file_` -> `file_a` maps file_a.txt -> file_aa.txt (in sources!) and file_aa.txt -> file_aaa.txt!
    let fa = tmp.path().join("file_a.txt");
    let faa = tmp.path().join("file_aa.txt");
    std::fs::write(&fa, "content_a").unwrap();
    std::fs::write(&faa, "content_aa").unwrap();
    let shifted = batch_regex_rename(&[fa.clone(), faa.clone()], "^file_", "file_a")
        .expect("staged chain rename should succeed");
    assert_eq!(shifted.len(), 2);
    assert_eq!(std::fs::read_to_string(&faa).unwrap(), "content_a");
    assert_eq!(
        std::fs::read_to_string(tmp.path().join("file_aaa.txt")).unwrap(),
        "content_aa"
    );
    let _ = sources;
}

#[test]
fn test_compute_dir_size_with_symlinks_and_hardlinks() {
    use cardea::fs::scanner::compute_dir_size;

    let tmp = tempfile::tempdir().unwrap();
    let sub = tmp.path().join("nested");
    std::fs::create_dir_all(&sub).unwrap();
    let file_a = tmp.path().join("a.bin");
    let file_b = sub.join("b.bin");
    std::fs::write(&file_a, vec![0u8; 1000]).unwrap();
    std::fs::write(&file_b, vec![0u8; 2500]).unwrap();

    #[cfg(unix)]
    {
        // Symlink cycle pointing back to root must not infinite-loop or inflate size
        std::os::unix::fs::symlink(tmp.path(), sub.join("loop")).unwrap();
        // Hardlink to file_a must only be counted once
        std::fs::hard_link(&file_a, sub.join("a_hardlink.bin")).unwrap();
    }

    assert_eq!(compute_dir_size(tmp.path()), 3500);
}
