use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use symphonia::core::io::MediaSource;
use tokio::sync::watch;

use crate::audio_streamer::ChunkProgress;

const WAIT_STEP: Duration = Duration::from_millis(8);

pub struct ProgressiveFileReader {
    file: File,
    pos: u64,
    static_len: Option<u64>,
    progress_rx: Option<watch::Receiver<ChunkProgress>>,
    cancelled: Arc<AtomicBool>,
    seek_generation: Arc<AtomicU64>,
}

impl ProgressiveFileReader {
    pub fn open(
        path: &Path,
        progress_rx: Option<watch::Receiver<ChunkProgress>>,
        cancelled: Arc<AtomicBool>,
        seek_generation: Arc<AtomicU64>,
    ) -> io::Result<Self> {
        let file = File::open(path)?;
        let static_len = if progress_rx.is_none() {
            file.metadata().ok().map(|m| m.len())
        } else {
            None
        };
        Ok(Self {
            file,
            pos: 0,
            static_len,
            progress_rx,
            cancelled,
            seek_generation,
        })
    }

    fn wait_for_offset(&self, needed_end: u64) -> io::Result<bool> {
        let Some(ref rx) = self.progress_rx else {
            return Ok(true);
        };
        let generation = self.seek_generation.load(Ordering::Relaxed);
        loop {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "decoder cancelled"));
            }
            if self.seek_generation.load(Ordering::Relaxed) != generation {
                return Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "decoder seek superseded while waiting for audio",
                ));
            }
            let snap = rx.borrow().clone();
            if let Some(err) = snap.error {
                return Err(io::Error::other(err));
            }
            if snap.written >= needed_end {
                return Ok(true);
            }
            if snap.done {
                return Ok(snap.written > self.pos);
            }
            if rx.has_changed().is_err() {
                return Ok(snap.written > self.pos);
            }
            std::thread::sleep(WAIT_STEP);
        }
    }
}

impl Read for ProgressiveFileReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "decoder cancelled"));
        }

        if !self.wait_for_offset(self.pos.saturating_add(1))? {
            return Ok(0);
        }

        let max_readable = if let Some(ref rx) = self.progress_rx {
            let written = rx.borrow().written;
            written.saturating_sub(self.pos) as usize
        } else {
            buf.len()
        };

        let to_read = buf.len().min(max_readable.max(1));
        self.file.seek(SeekFrom::Start(self.pos))?;
        let n = self.file.read(&mut buf[..to_read])?;
        self.pos = self.pos.saturating_add(n as u64);
        Ok(n)
    }
}

impl Seek for ProgressiveFileReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let len = self.byte_len().unwrap_or(0) as i64;
        let next = match pos {
            SeekFrom::Start(off) => off as i64,
            SeekFrom::Current(delta) => (self.pos as i64).saturating_add(delta),
            SeekFrom::End(delta) => len.saturating_add(delta),
        };
        if next < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "cannot seek before start of stream",
            ));
        }
        self.pos = next as u64;
        self.file.seek(SeekFrom::Start(self.pos))
    }
}

impl MediaSource for ProgressiveFileReader {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        if let Some(ref rx) = self.progress_rx {
            let snap = rx.borrow();
            snap.total_bytes.or_else(|| snap.done.then_some(snap.written))
        } else {
            self.static_len
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::{Duration, Instant};

    use tokio::sync::watch;

    use super::ProgressiveFileReader;
    use crate::audio_streamer::ChunkProgress;

    fn progress(written: u64, total: Option<u64>, done: bool) -> ChunkProgress {
        ChunkProgress {
            written,
            total_bytes: total,
            done,
            error: None,
        }
    }

    #[test]
    fn reads_and_seeks_across_progressively_written_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stream.part.m4a");
        std::fs::write(&path, b"hello ").unwrap();

        let (tx, rx) = watch::channel(ChunkProgress {
            written: 6,
            total_bytes: Some(11),
            done: false,
            error: None,
        });

        let writer_path = path.clone();
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            let mut f = std::fs::OpenOptions::new()
                .append(true)
                .open(&writer_path)
                .unwrap();
            f.write_all(b"world").unwrap();
            f.flush().unwrap();
            let _ = tx.send(ChunkProgress {
                written: 11,
                total_bytes: Some(11),
                done: true,
                error: None,
            });
        });

        let mut reader = ProgressiveFileReader::open(
            &path,
            Some(rx),
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicU64::new(0)),
        )
        .unwrap();
        let mut all = Vec::new();
        reader.read_to_end(&mut all).unwrap();
        assert_eq!(all, b"hello world");

        reader.seek(SeekFrom::Start(6)).unwrap();
        let mut tail = [0u8; 5];
        reader.read_exact(&mut tail).unwrap();
        assert_eq!(&tail, b"world");

        writer.join().unwrap();
    }

    #[test]
    fn a_superseded_seek_aborts_the_pending_wait_immediately() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stream.part.m4a");
        std::fs::write(&path, b"hello ").unwrap();

        let (_tx, rx) = watch::channel(progress(6, Some(64), false));
        let generation = Arc::new(AtomicU64::new(0));
        let mut reader = ProgressiveFileReader::open(
            &path,
            Some(rx),
            Arc::new(AtomicBool::new(false)),
            Arc::clone(&generation),
        )
        .unwrap();

        reader.seek(SeekFrom::Start(40)).unwrap();
        let seeker = {
            let generation = Arc::clone(&generation);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(40));
                generation.fetch_add(1, Ordering::Relaxed);
            })
        };

        let started = Instant::now();
        let mut buf = [0u8; 8];
        let err = reader.read(&mut buf).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::Interrupted);
        assert!(started.elapsed() < Duration::from_secs(2));
        seeker.join().unwrap();
    }

    #[test]
    fn a_finished_stream_that_is_shorter_ends_the_read_instead_of_blocking() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stream.part.m4a");
        std::fs::write(&path, b"hello").unwrap();

        let (_tx, rx) = watch::channel(progress(5, Some(5), true));
        let mut reader = ProgressiveFileReader::open(
            &path,
            Some(rx),
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicU64::new(0)),
        )
        .unwrap();

        reader.seek(SeekFrom::Start(5)).unwrap();
        let mut buf = [0u8; 4];
        assert_eq!(reader.read(&mut buf).unwrap(), 0);
    }

    #[test]
    fn a_dropped_progress_channel_does_not_hang_the_decoder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stream.part.m4a");
        std::fs::write(&path, b"hello").unwrap();

        let (tx, rx) = watch::channel(progress(5, None, false));
        drop(tx);
        let mut reader = ProgressiveFileReader::open(
            &path,
            Some(rx),
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicU64::new(0)),
        )
        .unwrap();

        reader.seek(SeekFrom::Start(20)).unwrap();
        let mut buf = [0u8; 4];
        let started = Instant::now();
        assert_eq!(reader.read(&mut buf).unwrap(), 0);
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(File::open(&path).is_ok());
    }
}
