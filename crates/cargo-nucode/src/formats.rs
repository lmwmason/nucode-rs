//! Firmware container formats built from ELF segments: raw binary, Intel HEX and UF2.

use crate::elf::Segment;
use crate::output::{CliError, Result};

/// Raw image from the lowest to the highest address, gaps filled with 0xFF. Returns the base address.
pub fn to_bin(segs: &[Segment]) -> (u32, Vec<u8>) {
    let start = segs.iter().map(|s| s.addr).min().unwrap_or(0);
    let end = segs
        .iter()
        .map(|s| s.addr as u64 + s.data.len() as u64)
        .max()
        .unwrap_or(0);
    let mut out = vec![0xFF; (end - start as u64) as usize];
    for s in segs {
        let o = (s.addr - start) as usize;
        out[o..o + s.data.len()].copy_from_slice(&s.data);
    }
    (start, out)
}

/// Intel HEX text with extended linear address records.
pub fn to_hex(segs: &[Segment]) -> String {
    fn record(out: &mut String, kind: u8, addr: u16, data: &[u8]) {
        let mut sum = (data.len() as u8)
            .wrapping_add((addr >> 8) as u8)
            .wrapping_add(addr as u8)
            .wrapping_add(kind);
        out.push_str(&format!(":{:02X}{:04X}{:02X}", data.len(), addr, kind));
        for b in data {
            out.push_str(&format!("{b:02X}"));
            sum = sum.wrapping_add(*b);
        }
        out.push_str(&format!("{:02X}\n", sum.wrapping_neg()));
    }
    let mut out = String::new();
    let mut upper = None;
    for s in segs {
        for (i, chunk) in s.data.chunks(16).enumerate() {
            let addr = s.addr + (i * 16) as u32;
            let hi = (addr >> 16) as u16;
            if upper != Some(hi) {
                record(&mut out, 4, 0, &hi.to_be_bytes());
                upper = Some(hi);
            }
            let mut piece = chunk;
            let mut a = addr;
            while !piece.is_empty() {
                let room = (0x10000 - (a & 0xFFFF)) as usize;
                let (now, rest) = piece.split_at(piece.len().min(room));
                record(&mut out, 0, a as u16, now);
                a += now.len() as u32;
                piece = rest;
                if !piece.is_empty() {
                    upper = Some((a >> 16) as u16);
                    record(&mut out, 4, 0, &((a >> 16) as u16).to_be_bytes());
                }
            }
        }
    }
    record(&mut out, 1, 0, &[]);
    out
}

const UF2_MAGIC0: u32 = 0x0A32_4655;
const UF2_MAGIC1: u32 = 0x9E5D_5157;
const UF2_MAGIC_END: u32 = 0x0AB1_6F30;
const UF2_FLAG_FAMILY: u32 = 0x0000_2000;
const UF2_PAYLOAD: usize = 256;

/// UF2 file: 256-byte payload blocks tagged with `family_id`.
pub fn to_uf2(segs: &[Segment], family_id: u32) -> Result<Vec<u8>> {
    let mut blocks: Vec<(u32, [u8; UF2_PAYLOAD])> = Vec::new();
    for s in segs {
        for (i, b) in s.data.iter().enumerate() {
            let addr = s.addr + i as u32;
            let base = addr & !(UF2_PAYLOAD as u32 - 1);
            let idx = match blocks.binary_search_by_key(&base, |b| b.0) {
                Ok(i) => i,
                Err(i) => {
                    blocks.insert(i, (base, [0xFF; UF2_PAYLOAD]));
                    i
                }
            };
            blocks[idx].1[(addr - base) as usize] = *b;
        }
    }
    if blocks.is_empty() {
        return Err(CliError::new(
            "empty-image",
            "firmware has no data".to_string(),
        ));
    }
    let total = blocks.len() as u32;
    let mut out = Vec::with_capacity(blocks.len() * 512);
    for (n, (addr, payload)) in blocks.iter().enumerate() {
        let mut blk = [0u8; 512];
        for (i, w) in [
            UF2_MAGIC0,
            UF2_MAGIC1,
            UF2_FLAG_FAMILY,
            *addr,
            UF2_PAYLOAD as u32,
            n as u32,
            total,
            family_id,
        ]
        .iter()
        .enumerate()
        {
            blk[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        blk[32..32 + UF2_PAYLOAD].copy_from_slice(payload);
        blk[508..512].copy_from_slice(&UF2_MAGIC_END.to_le_bytes());
        out.extend_from_slice(&blk);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(addr: u32, data: &[u8]) -> Segment {
        Segment {
            addr,
            data: data.to_vec(),
        }
    }

    #[test]
    fn bin_fills_gaps_with_ff() {
        let (base, bin) = to_bin(&[seg(0x100, &[1, 2]), seg(0x106, &[9])]);
        assert_eq!((base, bin), (0x100, vec![1, 2, 0xFF, 0xFF, 0xFF, 0xFF, 9]));
    }

    #[test]
    fn hex_matches_known_record_checksums() {
        let h = to_hex(&[seg(0x0800_0000, &[0x02, 0x33, 0x7A])]);
        let lines: Vec<_> = h.lines().collect();
        assert_eq!(lines[0], ":020000040800F2");
        assert_eq!(lines[1], ":0300000002337A4E");
        assert_eq!(lines[2], ":00000001FF");
    }

    #[test]
    fn hex_switches_upper_address_at_64k_boundary() {
        let h = to_hex(&[seg(0xFFFE, &[1, 2, 3, 4])]);
        assert!(h.contains(":020000040000FA") && h.contains(":020000040001F9"));
        assert!(h.contains(":02FFFE000102FE") && h.contains(":020000000304F7"));
    }

    #[test]
    fn uf2_block_layout_is_spec_compliant() {
        let uf2 = to_uf2(&[seg(0x1000, &[0xAA; 300])], 0xADA5_2840).unwrap();
        assert_eq!(uf2.len(), 2 * 512);
        let w = |b: usize, i: usize| {
            u32::from_le_bytes(
                uf2[b * 512 + i * 4..b * 512 + i * 4 + 4]
                    .try_into()
                    .unwrap(),
            )
        };
        assert_eq!(
            [w(0, 0), w(0, 1), w(0, 2), w(0, 3), w(0, 4)],
            [0x0A32_4655, 0x9E5D_5157, 0x2000, 0x1000, 256]
        );
        assert_eq!([w(0, 5), w(0, 6), w(0, 7)], [0, 2, 0xADA5_2840]);
        assert_eq!(w(1, 3), 0x1100);
        assert_eq!(w(1, 5), 1);
        assert_eq!(w(0, 127), 0x0AB1_6F30);
        assert_eq!(uf2[512 + 32 + 43], 0xAA);
        assert_eq!(uf2[512 + 32 + 44], 0xFF);
    }

    #[test]
    fn uf2_aligns_unaligned_segments_to_256() {
        let uf2 = to_uf2(&[seg(0x1010, &[1])], 1).unwrap();
        assert_eq!(u32::from_le_bytes(uf2[12..16].try_into().unwrap()), 0x1000);
        assert_eq!(uf2[32 + 0x10], 1);
    }

    #[test]
    fn uf2_rejects_empty_image() {
        assert_eq!(to_uf2(&[], 1).err().unwrap().code, "empty-image");
    }
}
