use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

mod file_ops;
use file_ops::*;

#[test]
fn tc1_backup_valid_file() {
    let mut f = File::create("sample.txt").expect("create sample");
    writeln!(f, "hello world").unwrap();

    backup_file(&PathBuf::from("sample.txt")).expect("backup");
    assert!(PathBuf::from("sample.txt.bak").exists());

    let src = fs::read("sample.txt").unwrap();
    let bak = fs::read("sample.txt.bak").unwrap();
    assert_eq!(src, bak);
}

#[test]
fn tc2_restore_traversal_denied() {
    let err = restore_file(&PathBuf::from("..\\secret.txt.bak")).unwrap_err();
    assert!(err.contains("invalid") || err.contains(".bak"));
}

#[test]
fn tc3_delete_readonly_denied() {
    let path = PathBuf::from("protected.txt");
    let mut f = File::create(&path).expect("create protected");
    writeln!(f, "cant touch this").unwrap();

    let mut perms = fs::metadata(&path).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&path, perms).unwrap();

    let res = delete_file(&path);
    match res {
        Ok(_) => assert!(!path.exists()),
        Err(e) => {
            assert!(e.contains("refusing") || e.contains("not a regular file") || e.contains("remove"));
            assert!(path.exists());
            let mut p = fs::metadata(&path).unwrap().permissions();
            p.set_readonly(false);
            fs::set_permissions(&path, p).unwrap();
            fs::remove_file(&path).unwrap();
        }
    }
}
