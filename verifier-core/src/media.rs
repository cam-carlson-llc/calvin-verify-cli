// verifier-core/src/media.rs

/// How much of a file `detect_mime` needs to see.
pub const DETECTION_BYTES: u64 = 512;

/// Identifies a supported format from the file's first bytes, never from its name.
pub fn detect_mime(start: &[u8]) -> Option<&'static str>
{
    match start
    {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n', ..] => Some("image/png"),
        [b'%', b'P', b'D', b'F', b'-', ..] => Some("application/pdf"),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some("image/gif"),
        [b'I', b'I', 0x2A, 0x00, ..] | [b'M', b'M', 0x00, 0x2A, ..] => Some("image/tiff"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'A', b'V', b'E', ..] => Some("audio/wav"),
        [_, _, _, _, b'f', b't', b'y', b'p', ..] => detect_iso_media(start),
        _ => None,
    }
}

/// HEIC, AVIF, MP4 and MOV share one container. Its file type box lists a main brand, a
/// version, then compatible brands; the first one we know names the format.
fn detect_iso_media(start: &[u8]) -> Option<&'static str>
{
    let box_size = u32::from_be_bytes(start.get(..4)?.try_into().ok()?) as usize;
    let content = start.get(8..box_size.min(start.len()))?;
    let (main_brand, rest) = content.split_at_checked(4)?;
    let compatible_brands = rest.get(4..).unwrap_or_default().chunks_exact(4);

    // Canon raw photos also claim to be MP4.
    if main_brand == b"crx "
    {
        return None;
    }

    let brands = || std::iter::once(main_brand).chain(compatible_brands.clone());

    brands().find_map(mime_for_brand)
        .or_else(|| brands().any(|brand| matches!(brand, b"mif1" | b"msf1")).then_some("image/heif"))
}

fn mime_for_brand(brand: &[u8]) -> Option<&'static str>
{
    match brand
    {
        b"heic" | b"heix" | b"heim" | b"heis" | b"hevc" | b"hevx" => Some("image/heic"),
        b"avif" | b"avis" => Some("image/avif"),
        b"qt  " => Some("video/quicktime"),
        b"M4A " | b"M4B " => Some("audio/mp4"),
        b"mp41" | b"mp42" | b"avc1" | b"dash" | b"M4V " | b"M4VH" | b"M4VP" | b"MSNV" => Some("video/mp4"),
        [b'i', b's', b'o', b'm' | b'2'..=b'9'] => Some("video/mp4"),
        _ => None,
    }
}

#[cfg(test)]
mod tests
{
    use super::detect_mime;

    #[test]
    fn recognizes_supported_containers_from_bytes()
    {
        for (bytes, mime) in [
            (&b"%PDF-"[..], "application/pdf"),
            (&b"GIF87a"[..], "image/gif"),
            (&b"GIF89a"[..], "image/gif"),
            (&b"II\x2a\x00"[..], "image/tiff"),
            (&b"MM\x00\x2a"[..], "image/tiff"),
            (&b"\xff\xd8\xff"[..], "image/jpeg"),
            (&b"\x89PNG\r\n\x1a\n"[..], "image/png"),
            (&b"RIFF\x04\x00\x00\x00WEBP"[..], "image/webp"),
            (&b"RIFF\x04\x00\x00\x00WAVE"[..], "audio/wav"),
        ]
        {
            assert_eq!(detect_mime(bytes), Some(mime));
            for length in 0..bytes.len()
            {
                assert_eq!(detect_mime(&bytes[..length]), None);
            }
        }

        assert_eq!(detect_mime(b"RIFF\x04\x00\x00\x00AVI "), None);
        assert_eq!(detect_mime(b"not actually a picture.webp"), None);
    }

    fn file_type_box(brands: &[&str]) -> Vec<u8>
    {
        let (main_brand, compatible) = brands.split_first().unwrap();
        let size = (16 + 4 * compatible.len()) as u32;

        [&size.to_be_bytes(), b"ftyp".as_slice(), main_brand.as_bytes(), &[0; 4], compatible.concat().as_bytes()].concat()
    }

    #[test]
    fn tells_iso_media_formats_apart_by_brand()
    {
        for (brands, mime) in [
            (&["heic", "mif1", "heic"][..], Some("image/heic")),
            (&["mif1", "heic"][..], Some("image/heic")),
            (&["mif1", "miaf"][..], Some("image/heif")),
            (&["avif", "mif1", "miaf"][..], Some("image/avif")),
            (&["mif1", "avif"][..], Some("image/avif")),
            (&["isom", "iso2", "avc1", "mp41"][..], Some("video/mp4")),
            (&["XYZ1", "mp42"][..], Some("video/mp4")),
            (&["qt  "][..], Some("video/quicktime")),
            (&["M4A ", "isom"][..], Some("audio/mp4")),
            (&["crx ", "isom"][..], None),
            (&["jp2 "][..], None),
        ]
        {
            assert_eq!(detect_mime(&file_type_box(brands)), mime, "{brands:?}");
        }
    }

    #[test]
    fn damaged_file_type_boxes_are_not_recognized()
    {
        let mut oversized = file_type_box(&["mp42"]);
        oversized[..4].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(detect_mime(&oversized), Some("video/mp4"));

        let mut undersized = file_type_box(&["mp42"]);
        undersized[..4].copy_from_slice(&3u32.to_be_bytes());
        assert_eq!(detect_mime(&undersized), None);
        assert_eq!(detect_mime(b"\x00\x00\x00\x10ftyp"), None);
    }
}
