use std::{
    fs::File,
    io::{BufRead, BufReader, Seek, SeekFrom},
    path::PathBuf,
    time::Duration,
};

use anyhow::{Context, Result};
use tokio::sync::mpsc;

pub async fn tail_file(path: PathBuf) -> Result<mpsc::Receiver<String>> {
    let (tx, rx) = mpsc::channel(128);
    tokio::task::spawn_blocking(move || -> Result<()> {
        let mut reader = BufReader::new(
            File::open(&path).with_context(|| format!("Could not open {}", path.display()))?,
        );
        reader.seek(SeekFrom::End(0))?;

        loop {
            let mut line = String::new();
            let read = reader.read_line(&mut line)?;
            if read == 0 {
                std::thread::sleep(Duration::from_millis(400));
                continue;
            }
            if tx.blocking_send(line).is_err() {
                break;
            }
        }
        Ok(())
    });

    Ok(rx)
}
