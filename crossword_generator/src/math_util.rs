use rand::Rng;
use std::cmp::{max, min};
use std::ops::Range;

pub(crate) fn rand_int(l: i64, r: i64) -> i64 {
    rand::thread_rng().gen_range(l..=r)
}

/// 重なっていることが確定している2つの半開区間x, yに対して、重複する部分の長さを算出する
pub(crate) fn range_overlap_length(x: Range<i32>, y: Range<i32>) -> usize {
    let overlap_start = max(x.start, y.start);
    let overlap_end = min(x.end, y.end);
    return (overlap_end - overlap_start) as usize;
}

#[cfg(test)]
mod test {
    use super::range_overlap_length;

    #[test]
    fn range_overlap_length_calc_is_correct() {
        let case1 = range_overlap_length(0..5, -3..2);
        let case2 = range_overlap_length(0..5, 3..7);
        let case3 = range_overlap_length(0..5, -1..7);
        let case4 = range_overlap_length(0..5, 1..5);

        assert_eq!(case1, 2);
        assert_eq!(case2, 2);
        assert_eq!(case3, 5);
        assert_eq!(case4, 4);
    }
}