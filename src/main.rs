use std::io::{self, Write};
use std::path::PathBuf;

mod file_ops;
mod logging;

fn read_line_prompt(prompt: &str) -> io::Result<String> {
    print!("{}", prompt);
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(buf.trim().to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
    }
}

fn run() -> Result<(), String> {
    let filename = read_line_prompt("Please enter your file name: ")
        .map_err(|e| format!("failed to read input: {}", e))?;
    let command = read_line_prompt("Please enter your command (backup, restore, delete): ")
        .map_err(|e| format!("failed to read input: {}", e))?;

    let path = PathBuf::from(&filename);

    match command.as_str() {
        "backup" => {
            file_ops::backup_file(&path)?;
            println!("Your backup created: {}", file_ops::backup_name(&path)?);
            Ok(())
        }
        "restore" => {
            file_ops::restore_file(&path)?;
            println!(
                "Restored from backup to original: {}",
                file_ops::original_name_from_backup(&path)?
            );
            Ok(())
        }
        "delete" => {
            file_ops::delete_file(&path)?;
            println!("File deleted: {}", filename);
            Ok(())
        }
        _ => Err("unknown command; use backup, restore, or delete".to_string()),
    }
}
