//! Reads Windows' `$I` files. Every item in the Recycle Bin is a pair:
//! `$Rxxxxxx.ext` (the file itself) and `$Ixxxxxx.ext` (where it came from,
//! when it was deleted and how big it was).
//!
//! Version 1 (Vista to 8.1): fixed 520-byte path.
//! Version 2 (Windows 10 and 11): path length, then the path.

pub const FILETIME_UNIX_OFFSET_SECS: i64 = 11_644_473_600;

#[derive(Debug, Clone, PartialEq)]
pub struct InfoRecord {
    pub version: u64,
    pub size: u64,
    /// Seconds since 1970.
    pub deleted_at: Option<i64>,
    pub original_path: String,
}

fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn utf16_until_nul(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|&unit| unit != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

pub fn filetime_to_unix(filetime: u64) -> Option<i64> {
    if filetime == 0 {
        return None;
    }
    Some((filetime / 10_000_000) as i64 - FILETIME_UNIX_OFFSET_SECS)
}

pub fn unix_to_filetime(secs: i64) -> u64 {
    ((secs + FILETIME_UNIX_OFFSET_SECS) as u64) * 10_000_000
}

pub fn parse(bytes: &[u8]) -> Result<InfoRecord, String> {
    let version = read_u64(bytes, 0).ok_or("too short")?;
    let size = read_u64(bytes, 8).ok_or("too short")?;
    let deleted_at = filetime_to_unix(read_u64(bytes, 16).ok_or("too short")?);
    let original_path = match version {
        1 => utf16_until_nul(bytes.get(24..24 + 520).ok_or("path missing")?),
        2 => {
            let chars = read_u32(bytes, 24).ok_or("too short")? as usize;
            let end = 28 + chars.checked_mul(2).ok_or("bad length")?;
            utf16_until_nul(bytes.get(28..end.min(bytes.len())).ok_or("path missing")?)
        }
        other => return Err(format!("unknown version {other}")),
    };
    if original_path.is_empty() {
        return Err("empty path".into());
    }
    Ok(InfoRecord {
        version,
        size,
        deleted_at,
        original_path,
    })
}

/// Builds a version-2 `$I` file (used by tests, and to mirror Windows exactly).
pub fn encode_v2(size: u64, deleted_at: i64, original_path: &str) -> Vec<u8> {
    let units: Vec<u16> = original_path.encode_utf16().chain(Some(0)).collect();
    let mut out = Vec::with_capacity(28 + units.len() * 2);
    out.extend_from_slice(&2u64.to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&unix_to_filetime(deleted_at).to_le_bytes());
    out.extend_from_slice(&(units.len() as u32).to_le_bytes());
    for unit in units {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_windows_10_format() {
        let bytes = encode_v2(1_234_567, 1_764_000_000, "C:\\Users\\Ray\\Videos\\clip.mp4");
        let record = parse(&bytes).unwrap();
        assert_eq!(record.version, 2);
        assert_eq!(record.size, 1_234_567);
        assert_eq!(record.deleted_at, Some(1_764_000_000));
        assert_eq!(record.original_path, "C:\\Users\\Ray\\Videos\\clip.mp4");
    }

    #[test]
    fn reads_vista_to_8_format() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1u64.to_le_bytes());
        bytes.extend_from_slice(&42u64.to_le_bytes());
        bytes.extend_from_slice(&unix_to_filetime(1_600_000_000).to_le_bytes());
        let mut path = vec![0u8; 520];
        for (i, unit) in "D:\\a.txt".encode_utf16().enumerate() {
            path[i * 2..i * 2 + 2].copy_from_slice(&unit.to_le_bytes());
        }
        bytes.extend_from_slice(&path);
        let record = parse(&bytes).unwrap();
        assert_eq!(record.version, 1);
        assert_eq!(record.size, 42);
        assert_eq!(record.original_path, "D:\\a.txt");
        assert_eq!(record.deleted_at, Some(1_600_000_000));
    }

    #[test]
    fn handles_non_english_names() {
        let bytes = encode_v2(1, 1_700_000_000, "C:\\Users\\Ray\\Música\\canción.mp3");
        assert_eq!(
            parse(&bytes).unwrap().original_path,
            "C:\\Users\\Ray\\Música\\canción.mp3"
        );
    }

    #[test]
    fn rejects_junk() {
        assert!(parse(&[1, 2, 3]).is_err());
        let mut bad = encode_v2(1, 1, "C:\\x");
        bad[0] = 9;
        assert!(parse(&bad).is_err());
        // A length that runs past the end is clipped, not a crash.
        let mut long = encode_v2(1, 1, "C:\\x");
        long[24..28].copy_from_slice(&9_999u32.to_le_bytes());
        assert_eq!(parse(&long).unwrap().original_path, "C:\\x");
    }
}
