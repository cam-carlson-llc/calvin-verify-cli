// verifier-core/src/source.rs

use std::io::{self, ErrorKind, Read, Seek, SeekFrom};

/// Remembers a failed read. The SDK reports a disk error and a damaged record in the same
/// way, but only the second one says something about the file.
pub struct Source<S>
{
    inner: S,
    error: Option<io::Error>,
}

impl<S> Source<S>
{
    pub fn new(inner: S) -> Self
    {
        Source { inner, error: None }
    }

    pub fn into_error(self) -> Option<io::Error>
    {
        self.error
    }
}

impl<S: Read> Read for Source<S>
{
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize>
    {
        self.inner.read(buffer).inspect_err(|e|
        {
            if e.kind() != ErrorKind::Interrupted
            {
                self.error = Some(copy_of(e));
            }
        })
    }
}

// Seek errors are not recorded: a damaged file can point to an impossible position.
impl<S: Seek> Seek for Source<S>
{
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64>
    {
        self.inner.seek(position)
    }
}

fn copy_of(error: &io::Error) -> io::Error
{
    match error.raw_os_error()
    {
        Some(code) => io::Error::from_raw_os_error(code),
        None => io::Error::new(error.kind(), error.to_string()),
    }
}
