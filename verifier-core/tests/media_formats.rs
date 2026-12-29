// verifier-core/tests/media_formats.rs

use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::PathBuf;

use verifier_core::{VerificationResult, VerificationStatus, verify_image_result, verify_media};

const SIGNED_MEDIA: [(&str, &str); 6] = [
    ("signed.heic", "image/heic"),
    ("signed.avif", "image/avif"),
    ("signed.mp4", "video/mp4"),
    ("signed-fragmented.mp4", "video/mp4"),
    ("signed.mov", "video/quicktime"),
    ("signed.m4a", "audio/mp4"),
];

fn read_media(name: &str) -> Vec<u8>
{
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/media").join(name)).unwrap()
}

fn position_of(bytes: &[u8], box_type: &[u8; 4]) -> usize
{
    bytes.windows(4).position(|window| window == box_type).unwrap()
}

/// Applies `edit` to a copy of every signed file and checks the resulting status.
fn assert_all(expected: VerificationStatus, edit: impl Fn(&mut Vec<u8>))
{
    for (name, mime) in SIGNED_MEDIA
    {
        let mut bytes = read_media(name);
        edit(&mut bytes);
        let VerificationResult { status, media_type, .. } = verify_image_result(&bytes);

        assert_eq!(status, expected, "{name}");
        assert_eq!(media_type.as_deref(), Some(mime), "{name}");
    }
}

#[test]
fn signed_files_are_intact()
{
    assert_all(VerificationStatus::VerifiedIntact, |_| {});
}

#[test]
fn changed_content_is_tampered()
{
    assert_all(VerificationStatus::Tampered, |bytes|
    {
        let content = position_of(bytes, b"mdat") + 60;
        bytes[content] ^= 1;
    });
    assert_all(VerificationStatus::Tampered, |bytes| bytes.extend([0; 64]));
}

#[test]
fn files_without_a_record_are_unsigned()
{
    // Relabelling the record's box as free space leaves a playable, unsigned file.
    assert_all(VerificationStatus::Unsigned, |bytes|
    {
        let record = position_of(bytes, b"uuid");
        bytes[record..record + 4].copy_from_slice(b"free");
    });
}

/// A disk that fails after the first 4 KB.
struct FailingDisk(Cursor<Vec<u8>>);

impl Read for FailingDisk
{
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize>
    {
        if self.0.position() >= 4096
        {
            return Err(io::Error::other("disk error"));
        }

        let available = (4096 - self.0.position()) as usize;
        let length = buffer.len().min(available);
        self.0.read(&mut buffer[..length])
    }
}

impl Seek for FailingDisk
{
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64>
    {
        self.0.seek(position)
    }
}

#[test]
fn a_read_error_is_not_reported_as_a_result()
{
    let error = verify_media(FailingDisk(Cursor::new(read_media("signed.mp4"))), None).unwrap_err();

    assert_eq!(error.to_string(), "disk error");
}

#[test]
fn a_deeply_nested_pdf_does_not_crash()
{
    let nesting = 10_000;
    let result = verify_image_result(&pdf_with_nested_arrays(nesting));

    assert_eq!(result.media_type.as_deref(), Some("application/pdf"));
    assert_eq!(result.status, VerificationStatus::Unsigned);
}

fn pdf_with_nested_arrays(depth: usize) -> Vec<u8>
{
    let header = "%PDF-1.7\n";
    let catalog = format!("1 0 obj\n<< /Type /Catalog /X {}{} >>\nendobj\n", "[".repeat(depth), "]".repeat(depth));
    let xref_position = header.len() + catalog.len();

    format!(
        "{header}{catalog}xref\n0 2\n0000000000 65535 f \n{:010} 00000 n \n\
         trailer\n<< /Size 2 /Root 1 0 R >>\nstartxref\n{xref_position}\n%%EOF\n",
        header.len(),
    ).into_bytes()
}
