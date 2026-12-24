//! Opening a file and recognising its format.

use std::fs::File;
use std::io::{Read, Result, Seek, SeekFrom};
use std::path::Path;

use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::well_known::{
    FORMAT_ID_FLAC, FORMAT_ID_MP1, FORMAT_ID_MP2, FORMAT_ID_MP3,
};
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;

use crate::OpenError;

pub(crate) type Reader = Box<dyn FormatReader>;

/// A file up to `end`, opened for reading only.
struct Source {
    file: File,
    position: u64,
    end: u64,
    seekable: bool,
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let left = self.end.saturating_sub(self.position);
        let read = (&mut self.file).take(left).read(buf)?;
        self.position += read as u64;
        Ok(read)
    }
}

impl Seek for Source {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        self.position = match to {
            SeekFrom::End(offset) => {
                let to = self.end.checked_add_signed(offset);
                let to = to.ok_or(std::io::ErrorKind::InvalidInput)?;
                self.file.seek(SeekFrom::Start(to))?
            }
            to => self.file.seek(to)?,
        };
        Ok(self.position)
    }
}

impl MediaSource for Source {
    fn is_seekable(&self) -> bool {
        self.seekable
    }

    fn byte_len(&self) -> Option<u64> {
        self.seekable.then_some(self.end)
    }
}

/// Opens a file. `true` when it could only be read forwards, because its
/// structure is broken.
pub(crate) fn open(path: &Path) -> std::result::Result<(Reader, bool), OpenError> {
    let len = std::fs::metadata(path)?.len();
    let format = match probe(path, len, true) {
        Ok(format) => format,
        // Many readers look at the end of the file first, which an
        // interrupted download does not have. The start may still be good.
        Err(error @ (OpenError::Malformed(_) | OpenError::Unsupported)) => {
            return match open_forward(path) {
                Ok(format) => Ok((format, true)),
                // It was recognised after all.
                Err(forward @ OpenError::Malformed(_)) => Err(forward),
                Err(_) if is_mp4(path)? => Err(OpenError::Malformed("it has no index".to_owned())),
                Err(_) => Err(error),
            };
        }
        Err(error) => return Err(error),
    };
    match format.format_info().format {
        // Without a length in the file, symphonia estimates one from the
        // first frames of a stream it can seek in, and trims the audio to
        // it. This stream is only read forwards.
        FORMAT_ID_MP1 | FORMAT_ID_MP2 | FORMAT_ID_MP3 => Ok((probe(path, len, false)?, false)),
        // symphonia takes a tag after the audio for a part of the last
        // frame, and drops both.
        FORMAT_ID_FLAC => match without_tags(&mut File::open(path)?, len)? {
            end if end < len => Ok((probe(path, end, true)?, false)),
            _ => Ok((format, false)),
        },
        _ => Ok((format, false)),
    }
}

/// Whether a file starts as an MP4 does. symphonia does not recognise one
/// that was cut before its index.
fn is_mp4(path: &Path) -> Result<bool> {
    let head = tail::<8>(&mut File::open(path)?, 8, 8);
    Ok(matches!(head, Ok(Some([.., b'f', b't', b'y', b'p']))))
}

/// Opens a file as a stream that cannot seek.
pub(crate) fn open_forward(path: &Path) -> std::result::Result<Reader, OpenError> {
    probe(path, std::fs::metadata(path)?.len(), false)
}

/// Recognises the format of a file. Its content decides; the extension is a
/// hint.
fn probe(path: &Path, end: u64, seekable: bool) -> std::result::Result<Reader, OpenError> {
    let source = Source {
        file: File::open(path)?,
        position: 0,
        end,
        seekable,
    };
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    Ok(symphonia::default::get_probe().probe(
        &hint,
        MediaSourceStream::new(Box::new(source), Default::default()),
        FormatOptions::default(),
        MetadataOptions::default(),
    )?)
}

const ID3V1_LEN: u64 = 128;
const APE_EDGE_LEN: u64 = 32;

/// Where the audio ends when ID3v1 and APEv2 tags follow it.
fn without_tags(file: &mut File, len: u64) -> Result<u64> {
    let mut end = len;
    loop {
        if tail::<3>(file, end, ID3V1_LEN)?.as_ref() == Some(b"TAG") {
            end -= ID3V1_LEN;
            continue;
        }
        let Some(edge) = tail::<24>(file, end, APE_EDGE_LEN)? else {
            return Ok(end);
        };
        // "APETAGEX", version, size without the header, items, flags.
        let [
            b'A',
            b'P',
            b'E',
            b'T',
            b'A',
            b'G',
            b'E',
            b'X',
            _,
            _,
            _,
            _,
            s0,
            s1,
            s2,
            s3,
            ..,
            flags,
        ] = edge
        else {
            return Ok(end);
        };
        let header = if flags & 0x80 != 0 { APE_EDGE_LEN } else { 0 };
        let size = u64::from(u32::from_le_bytes([s0, s1, s2, s3])).max(APE_EDGE_LEN) + header;
        match end.checked_sub(size) {
            Some(start) => end = start,
            None => return Ok(end),
        }
    }
}

/// `N` bytes that start `back` bytes before `end`.
fn tail<const N: usize>(file: &mut File, end: u64, back: u64) -> Result<Option<[u8; N]>> {
    let Some(at) = end.checked_sub(back) else {
        return Ok(None);
    };
    file.seek(SeekFrom::Start(at))?;
    let mut bytes = [0; N];
    file.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}
