use std::env;
use std::fs;
use std::path::Path;
use std::time::SystemTime;
use std::io;

fn main() -> io::Result<()> {

    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Utilizzo: {} <PATH>", args[0]);
        std::process::exit(1);
    }
    let path = Path::new(&args[1]);

    if !path.is_dir() {
        eprintln!("Errore: '{}' non è una directory valida.", path.display());
        std::process::exit(1);
    }

    let mut files: Vec<(SystemTime, String)> = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_path = entry.path();
        if file_path.is_file() {
            let metadata = fs::metadata(&file_path)?;
            let modified = metadata.modified()?;
            files.push((modified, file_path.display().to_string()));
        }
    }

    files.sort_by(|a, b| b.0.cmp(&a.0));

    for (timestamp, file_path) in files {
        let datetime: chrono::DateTime<chrono::Local> = timestamp.into();
        println!("{} {}", datetime.format("%Y-%m-%d %H:%M"), file_path);
    }

    Ok(())
}

