//! A small zip reader and writer for `.ReaperThemeZip` files (stored and
//! deflated entries, no encryption, no zip64).
use std::collections::BTreeMap;

fn crc_table() -> [u32; 256] {
    let mut t = [0u32; 256];
    for (i, v) in t.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *v = c;
    }
    t
}

pub fn crc32(data: &[u8]) -> u32 {
    let t = crc_table();
    let mut c = 0xFFFF_FFFFu32;
    for b in data {
        c = t[((c ^ *b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

fn u16le(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}

fn u32le(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

/// All files of an archive by path (directories left out).
pub fn read(data: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let bad = |w: &str| format!("not a readable zip archive ({w})");
    // End of central directory: search backwards.
    let min = data.len().saturating_sub(22 + 65535);
    let eocd = (min..data.len().saturating_sub(21))
        .rev()
        .find(|&i| data[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])
        .ok_or_else(|| bad("no directory"))?;
    let count = u16le(data, eocd + 10).ok_or_else(|| bad("count"))? as usize;
    let mut p = u32le(data, eocd + 16).ok_or_else(|| bad("offset"))? as usize;
    let mut out = BTreeMap::new();
    for _ in 0..count {
        if u32le(data, p) != Some(0x0201_4b50) {
            return Err(bad("entry"));
        }
        let method = u16le(data, p + 10).ok_or_else(|| bad("method"))?;
        let csize = u32le(data, p + 20).ok_or_else(|| bad("size"))? as usize;
        let usize_ = u32le(data, p + 24).ok_or_else(|| bad("size"))? as usize;
        let nlen = u16le(data, p + 28).ok_or_else(|| bad("name"))? as usize;
        let xlen = u16le(data, p + 30).ok_or_else(|| bad("extra"))? as usize;
        let clen = u16le(data, p + 32).ok_or_else(|| bad("comment"))? as usize;
        let local = u32le(data, p + 42).ok_or_else(|| bad("local"))? as usize;
        let name =
            String::from_utf8_lossy(data.get(p + 46..p + 46 + nlen).ok_or_else(|| bad("name"))?)
                .replace('\\', "/");
        p += 46 + nlen + xlen + clen;
        if name.ends_with('/') {
            continue;
        }
        if u32le(data, local) != Some(0x0403_4b50) {
            return Err(bad("local header"));
        }
        let ln = u16le(data, local + 26).ok_or_else(|| bad("local"))? as usize;
        let lx = u16le(data, local + 28).ok_or_else(|| bad("local"))? as usize;
        let start = local + 30 + ln + lx;
        let raw = data.get(start..start + csize).ok_or_else(|| bad("data"))?;
        let bytes = match method {
            0 => raw.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, usize_.max(1) * 2 + 1024)
                .map_err(|_| bad("deflate"))?,
            m => return Err(format!("zip method {m} is not supported")),
        };
        if name.contains("..") || name.starts_with('/') {
            return Err(format!("unsafe path in archive: {name}"));
        }
        out.insert(name, bytes);
    }
    Ok(out)
}

/// Write an archive; text files are deflated, pictures stored.
pub fn write(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    // 1 January 2026, 00:00, in DOS time: stable archives for the same input.
    let (dtime, ddate) = (0u16, ((2026 - 1980) << 9 | 1 << 5 | 1) as u16);
    for (name, data) in files {
        let crc = crc32(data);
        let deflate = !name.ends_with(".png") && data.len() > 64;
        let body = if deflate {
            miniz_oxide::deflate::compress_to_vec(data, 6)
        } else {
            data.clone()
        };
        let method: u16 = if deflate { 8 } else { 0 };
        let offset = out.len() as u32;
        let nb = name.as_bytes();
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&dtime.to_le_bytes());
        out.extend_from_slice(&ddate.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(nb);
        out.extend_from_slice(&body);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&dtime.to_le_bytes());
        central.extend_from_slice(&ddate.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(body.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0u8; 8]); // extra, comment, disk, internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(nb);
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let files = vec![
            ("a/rtconfig.txt".to_string(), b"version 7.0\n".repeat(20)),
            ("a/x.png".to_string(), vec![1, 2, 3]),
        ];
        let z = write(&files);
        let back = read(&z).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back["a/rtconfig.txt"], files[0].1);
        assert_eq!(back["a/x.png"], vec![1, 2, 3]);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
