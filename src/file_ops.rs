use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter};
use std::path::{Component, Path, PathBuf};

use crate::logging::log_action;

const MAX_NAME_LEN: usize = 128;

fn is_allowed_filename(s: &str) -> bool {
    if s.is_empty() || s.len() > MAX_NAME_LEN {
        return false;
    }
    if s.contains(['\\', '/', ':']) {
        return false;
    }
    if s.contains("..") {
        return false;
    }
    s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b'.' | b'_' | b'-'))
}

fn ensure_cwd_containment(p: &Path) -> io::Result<PathBuf> {
    if p.components().any(|c| matches!(c, Component::RootDir | Component::Prefix(_))) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "absolute paths are not allowed",
        ));
    }
    let name = p
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid filename"))?;
    let name_str = name.to_string_lossy();
    if !is_allowed_filename(&name_str) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid or unsafe filename",
        ));
    }
    Ok(PathBuf::from(name))
}

pub fn backup_name(path: &Path) -> Result<String, String> {
    let safe = ensure_cwd_containment(path).map_err(|e| e.to_string())?;
    let name = safe.file_name().and_then(|s| s.to_str()).ok_or("invalid filename")?;
    if name.ends_with(".bak") {
        return Err("refusing to create backup of a .bak file".to_string());
    }
    Ok(format!("{}.bak", name))
}

pub fn original_name_from_backup(path: &Path) -> Result<String, String> {
    let safe = ensure_cwd_containment(path).map_err(|e| e.to_string())?;
    let name = safe.file_name().and_then(|s| s.to_str()).ok_or("invalid filename")?;
    if !name.ends_with(".bak") {
        return Err("restore requires a .bak file".to_string());
    }
    Ok(name.trim_end_matches(".bak").to_string())
}

pub fn backup_file(path: &Path) -> Result<(), String> {
    let safe = ensure_cwd_containment(path).map_err(|e| e.to_string())?;
    let src = safe.clone();
    let backup = PathBuf::from(backup_name(&safe)?);

    let meta = fs::metadata(&src).map_err(|e| format!("cannot stat source: {}", e))?;
    if !meta.is_file() {
        return Err("source is not a regular file".to_string());
    }

    if backup.exists() {
        let _ = log_action("BACKUP", src.to_string_lossy().as_ref(), "ERR: backup exists");
        return Err("backup already exists".to_string());
    }

    let mut reader = BufReader::new(File::open(&src).map_err(|e| format!("open source: {}", e))?);
    let tmp = PathBuf::from(format!("{}.tmp", backup.to_string_lossy()));
    let mut writer = BufWriter::new(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| format!("create temp: {}", e))?,
    );

    io::copy(&mut reader, &mut writer).map_err(|e| format!("copy: {}", e))?;
    fs::rename(&tmp, &backup).map_err(|e| format!("finalize: {}", e))?;

    let _ = log_action("BACKUP", src.to_string_lossy().as_ref(), "OK");
    Ok(())
}

pub fn restore_file(path: &Path) -> Result<(), String> {
    let safe = ensure_cwd_containment(path).map_err(|e| e.to_string())?;
    let backup = safe.clone();
    let original_name = original_name_from_backup(&safe)?;
    let dest = PathBuf::from(&original_name);

    let meta = fs::metadata(&backup).map_err(|e| format!("cannot stat backup: {}", e))?;
    if !meta.is_file() {
        return Err("backup is not a regular file".to_string());
    }

    if dest.exists() {
        let _ = log_action("RESTORE", backup.to_string_lossy().as_ref(), "ERR: target exists");
        return Err("target file already exists; refusing to overwrite".to_string());
    }

    let mut reader = BufReader::new(File::open(&backup).map_err(|e| format!("open backup: {}", e))?);
    let tmp = PathBuf::from(format!("{}.tmp", dest.to_string_lossy()));
    let mut writer = BufWriter::new(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| format!("create temp: {}", e))?,
    );

    io::copy(&mut reader, &mut writer).map_err(|e| format!("copy: {}", e))?;
    fs::rename(&tmp, &dest).map_err(|e| format!("finalize: {}", e))?;

    let _ = log_action("RESTORE", backup.to_string_lossy().as_ref(), "OK");
    Ok(())
}

pub fn delete_file(path: &Path) -> Result<(), String> {
    let safe = ensure_cwd_containment(path).map_err(|e| e.to_string())?;
    let meta = fs::symlink_metadata(&safe).map_err(|e| format!("cannot stat: {}", e))?;

    if meta.file_type().is_symlink() {
        let _ = log_action("DELETE", safe.to_string_lossy().as_ref(), "ERR: symlink not allowed");
        return Err("refusing to delete symlinks".to_string());
    }
    if !meta.is_file() {
        let _ = log_action("DELETE", safe.to_string_lossy().as_ref(), "ERR: not a regular file");
        return Err("not a regular file".to_string());
    }

    fs::remove_file(&safe).map_err(|e| format!("remove: {}", e))?;
    let _ = log_action("DELETE", safe.to_string_lossy().as_ref(), "OK");
    Ok(())
}
