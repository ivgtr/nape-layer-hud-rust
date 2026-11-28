/// Nape A3 notifications: raw report, or Windows report ID 0 followed by 32 bytes.
pub fn decode(bytes: &[u8]) -> Option<u8> {
    let b = match bytes {
        b if b.len() == 32 => b,
        b if b.len() == 33 && b[0] == 0 => &b[1..],
        _ => return None,
    };
    if b[0] == 0xa3 && (1..=8).contains(&b[1]) && b[2] <= 7 && b[3] <= 4 {
        Some(b[1] - 1)
    } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_layers() {
        for l in 1..=8 {
            let mut b = [0;32]; b[..4].copy_from_slice(&[0xa3,l,7,4]);
            assert_eq!(decode(&b),Some(l-1));
            let mut r = [0;33]; r[1..].copy_from_slice(&b);
            assert_eq!(decode(&r),Some(l-1));
        }
    }
    #[test]
    fn rejects_noise() {
        let mut b = [0;32];
        for header in [[0xab,1,0,0],[0xa3,0,0,0],[0xa3,9,0,0],[0xa3,1,8,0],[0xa3,1,0,5]] {
            b[..4].copy_from_slice(&header); assert_eq!(decode(&b),None);
        }
        assert_eq!(decode(&[0xa3,1,0,0]),None);
        let mut r=[0;33];r[..5].copy_from_slice(&[1,0xa3,1,0,0]);assert_eq!(decode(&r),None);
    }
}
