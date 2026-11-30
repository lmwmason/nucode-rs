//! Minimal ELF32 little-endian reader: loadable segments and a flash/RAM size report.

use crate::output::{CliError, Result};

pub struct Segment {
    pub addr: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sizes {
    /// Read-only and executable sections (flash).
    pub text: u64,
    /// Initialized writable sections (flash and RAM).
    pub data: u64,
    /// Zero-initialized sections (RAM only).
    pub bss: u64,
}

impl Sizes {
    pub fn flash(&self) -> u64 {
        self.text + self.data
    }
    pub fn ram(&self) -> u64 {
        self.data + self.bss
    }
}

fn bad(msg: &str) -> CliError {
    CliError::new("bad-elf", msg.to_string())
}

fn u16_at(b: &[u8], o: usize) -> Result<u16> {
    b.get(o..o + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| bad("truncated ELF"))
}

fn u32_at(b: &[u8], o: usize) -> Result<u32> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| bad("truncated ELF"))
}

fn header(b: &[u8]) -> Result<()> {
    if b.get(..4) != Some(b"\x7fELF") {
        return Err(bad("not an ELF file"));
    }
    if b[4] != 1 || b[5] != 1 {
        return Err(bad("only 32-bit little-endian ELF is supported"));
    }
    Ok(())
}

/// Loadable segments placed at their load (flash) addresses.
pub fn segments(b: &[u8]) -> Result<Vec<Segment>> {
    header(b)?;
    let phoff = u32_at(b, 28)? as usize;
    let phentsize = u16_at(b, 42)? as usize;
    let phnum = u16_at(b, 44)? as usize;
    let mut out = Vec::new();
    for i in 0..phnum {
        let o = phoff + i * phentsize;
        if u32_at(b, o)? != 1 {
            continue;
        }
        let offset = u32_at(b, o + 4)? as usize;
        let paddr = u32_at(b, o + 12)?;
        let filesz = u32_at(b, o + 16)? as usize;
        if filesz == 0 {
            continue;
        }
        let data = b
            .get(offset..offset + filesz)
            .ok_or_else(|| bad("segment outside file"))?;
        out.push(Segment {
            addr: paddr,
            data: data.to_vec(),
        });
    }
    if out.is_empty() {
        return Err(bad("no loadable segments"));
    }
    out.sort_by_key(|s| s.addr);
    Ok(out)
}

/// Flash and RAM usage from the section headers.
pub fn sizes(b: &[u8]) -> Result<Sizes> {
    header(b)?;
    let shoff = u32_at(b, 32)? as usize;
    let shentsize = u16_at(b, 46)? as usize;
    let shnum = u16_at(b, 48)? as usize;
    let mut s = Sizes::default();
    for i in 0..shnum {
        let o = shoff + i * shentsize;
        let kind = u32_at(b, o + 4)?;
        let flags = u32_at(b, o + 8)?;
        let size = u32_at(b, o + 20)? as u64;
        let (write, alloc) = (flags & 1 != 0, flags & 2 != 0);
        if !alloc || size == 0 {
            continue;
        }
        match (kind, write) {
            (1, false) => s.text += size,
            (1, true) => s.data += size,
            (8, _) => s.bss += size,
            _ => {}
        }
    }
    Ok(s)
}

#[cfg(test)]
pub(crate) mod fixture {
    /// Builds a tiny ELF32 with one loadable segment and sections `.text`, `.data`, `.bss`.
    pub fn tiny_elf(load_addr: u32, payload: &[u8], bss: u32) -> Vec<u8> {
        let ehsize = 52usize;
        let phsize = 32usize;
        let data_off = ehsize + phsize;
        let sh_off = data_off + payload.len();
        let mut b = vec![0u8; sh_off + 4 * 40];
        b[..4].copy_from_slice(b"\x7fELF");
        b[4] = 1;
        b[5] = 1;
        b[28..32].copy_from_slice(&(ehsize as u32).to_le_bytes());
        b[32..36].copy_from_slice(&(sh_off as u32).to_le_bytes());
        b[42..44].copy_from_slice(&(phsize as u16).to_le_bytes());
        b[44..46].copy_from_slice(&1u16.to_le_bytes());
        b[46..48].copy_from_slice(&40u16.to_le_bytes());
        b[48..50].copy_from_slice(&4u16.to_le_bytes());
        let p = ehsize;
        b[p..p + 4].copy_from_slice(&1u32.to_le_bytes());
        b[p + 4..p + 8].copy_from_slice(&(data_off as u32).to_le_bytes());
        b[p + 12..p + 16].copy_from_slice(&load_addr.to_le_bytes());
        b[p + 16..p + 20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        b[data_off..data_off + payload.len()].copy_from_slice(payload);
        let half = (payload.len() / 2) as u32;
        for (i, (kind, flags, size)) in [
            (0u32, 0u32, 0u32),
            (1, 6, half),
            (1, 3, payload.len() as u32 - half),
            (8, 3, bss),
        ]
        .iter()
        .enumerate()
        {
            let o = sh_off + i * 40;
            b[o + 4..o + 8].copy_from_slice(&kind.to_le_bytes());
            b[o + 8..o + 12].copy_from_slice(&flags.to_le_bytes());
            b[o + 20..o + 24].copy_from_slice(&size.to_le_bytes());
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::tiny_elf;
    use super::*;

    #[test]
    fn reads_load_address_and_bytes() {
        let elf = tiny_elf(0x1000, &[1, 2, 3, 4], 8);
        let seg = segments(&elf).unwrap();
        assert_eq!(
            (seg[0].addr, seg[0].data.as_slice()),
            (0x1000, &[1u8, 2, 3, 4][..])
        );
    }

    #[test]
    fn classifies_sections_into_flash_and_ram() {
        let s = sizes(&tiny_elf(0, &[0; 10], 100)).unwrap();
        assert_eq!(
            s,
            Sizes {
                text: 5,
                data: 5,
                bss: 100
            }
        );
        assert_eq!((s.flash(), s.ram()), (10, 105));
    }

    #[test]
    fn rejects_non_elf_and_wrong_class() {
        assert_eq!(segments(b"not an elf").err().unwrap().code, "bad-elf");
        let mut elf = tiny_elf(0, &[0; 4], 0);
        elf[4] = 2;
        assert!(segments(&elf).is_err());
    }

    #[test]
    fn rejects_truncated_files() {
        let elf = tiny_elf(0, &[0; 4], 0);
        assert!(segments(&elf[..40]).is_err());
        assert!(sizes(&elf[..60]).is_err());
    }
}
