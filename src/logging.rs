use std::fs::OpenOptions;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

fn timestamp() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("epoch={}s", now.as_secs())
}

pub fn log_action(op: &str, file: &str, result: &str) -> io::Result<()> {
    let mut f = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logfile.txt")?;
    writeln!(f, "{} {} {} {}", timestamp(), op, file, result)?;
    Ok(())
}
