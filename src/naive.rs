/// Parallel Bit Extract (PEXT) - ナイーブ実装
///
/// マスクで指定されたビット位置からソースのビットを抽出し、
/// 結果の下位ビットに連続して詰める。
///
/// # Example
/// ```
/// use vppext::naive::pext;
/// assert_eq!(pext(0b1010_1100, 0b1111_0000), 0b0000_1010);
/// ```
pub fn pext(src: u64, mask: u64) -> u64 {
    let mut result = 0u64;
    let mut mask = mask;
    let mut dest_bit = 1u64;

    while mask != 0 {
        let src_bit = mask.isolate_lowest_one();
        if src & src_bit != 0 {
            result |= dest_bit;
        }
        mask ^= src_bit; // 最下位の1ビットをクリア
        dest_bit <<= 1;
    }

    result
}

/// Parallel Bit Deposit (PDEP) - ナイーブ実装
///
/// ソースの下位ビットをマスクで指定された位置に配置する。
///
/// # Example
/// ```
/// use vppext::naive::pdep;
/// assert_eq!(pdep(0b0000_1010, 0b1111_0000), 0b1010_0000);
/// ```
pub fn pdep(src: u64, mask: u64) -> u64 {
    let mut result = 0u64;
    let mut mask = mask;
    let mut src_bit = 1u64;

    while mask != 0 {
        let dest_bit = mask.isolate_lowest_one();
        if src & src_bit != 0 {
            result |= dest_bit;
        }
        mask ^= dest_bit; // 最下位の1ビットをクリア
        src_bit <<= 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pext_basic() {
        // マスク上位4ビットを抽出
        assert_eq!(pext(0b1010_1100, 0b1111_0000), 0b1010);
        // マスク下位4ビットを抽出
        assert_eq!(pext(0b1010_1100, 0b0000_1111), 0b1100);
    }

    #[test]
    fn test_pext_scattered() {
        // 散在するビットを抽出
        assert_eq!(pext(0b1010_1010, 0b1010_1010), 0b1111);
        assert_eq!(pext(0b0101_0101, 0b1010_1010), 0b0000);
    }

    #[test]
    fn test_pext_edge_cases() {
        assert_eq!(pext(0xFFFF_FFFF_FFFF_FFFF, 0), 0);
        assert_eq!(pext(0, 0xFFFF_FFFF_FFFF_FFFF), 0);
        assert_eq!(
            pext(0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF),
            0xFFFF_FFFF_FFFF_FFFF
        );
    }

    #[test]
    fn test_pdep_basic() {
        // 下位4ビットをマスク上位4ビット位置に配置
        assert_eq!(pdep(0b1010, 0b1111_0000), 0b1010_0000);
        // 下位4ビットをマスク下位4ビット位置に配置
        assert_eq!(pdep(0b1010, 0b0000_1111), 0b0000_1010);
    }

    #[test]
    fn test_pdep_scattered() {
        // 散在するビット位置に配置
        assert_eq!(pdep(0b1111, 0b1010_1010), 0b1010_1010);
        assert_eq!(pdep(0b0101, 0b1010_1010), 0b0010_0010);
    }

    #[test]
    fn test_pdep_edge_cases() {
        assert_eq!(pdep(0xFFFF_FFFF_FFFF_FFFF, 0), 0);
        assert_eq!(pdep(0, 0xFFFF_FFFF_FFFF_FFFF), 0);
        assert_eq!(
            pdep(0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF),
            0xFFFF_FFFF_FFFF_FFFF
        );
    }

    #[test]
    fn test_pext_pdep_roundtrip() {
        // PDEP後にPEXTで元に戻ることを確認
        let src = 0b1010_1100u64;
        let mask = 0xFF00u64;
        let deposited = pdep(src, mask);
        let extracted = pext(deposited, mask);
        assert_eq!(extracted, src & ((1 << mask.count_ones()) - 1));
    }
}
