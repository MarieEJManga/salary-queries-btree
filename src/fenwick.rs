
/// Fenwick Tree (Binary Indexed Tree).
/// Supports point updates and prefix-sum queries in O(log n).
pub struct FenwickTree {
    tree: Vec<i64>,
}

impl FenwickTree {
    pub fn new(size: usize) -> Self {
        Self {
            tree: vec![0; size + 1],
        }
    }

    /// Add delta to the value at a zero-based index.
    pub fn add(&mut self, index: usize, delta: i64) {
        let mut i = index + 1;

        while i < self.tree.len() {
            self.tree[i] += delta;
            i += i & (!i + 1);
        }
    }

    /// Sum of elements in [0, end).
    pub fn prefix_sum(&self, end: usize) -> i64 {
        let mut i = end;
        let mut sum = 0;

        while i > 0 {
            sum += self.tree[i];
            i &= i - 1;
        }

        sum
    }

    /// Sum of elements in [left, right).
    pub fn range_sum(&self, left: usize, right: usize) -> i64 {
        self.prefix_sum(right) - self.prefix_sum(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_updates_and_prefix_sum() {
        let mut bit = FenwickTree::new(5);

        bit.add(0, 2);
        bit.add(1, 3);
        bit.add(2, 5);
        bit.add(3, 1);
        bit.add(4, 4);

        assert_eq!(bit.prefix_sum(1), 2);
        assert_eq!(bit.prefix_sum(3), 10);
        assert_eq!(bit.prefix_sum(5), 15);
    }

    #[test]
    fn test_range_sum() {
        let mut bit = FenwickTree::new(5);

        bit.add(0, 2);
        bit.add(1, 3);
        bit.add(2, 5);
        bit.add(3, 1);
        bit.add(4, 4);

        assert_eq!(bit.range_sum(1, 4), 9);
        assert_eq!(bit.range_sum(0, 5), 15);
        assert_eq!(bit.range_sum(2, 2), 0);
    }

    #[test]
    fn test_negative_updates() {
        let mut bit = FenwickTree::new(3);

        bit.add(0, 5);
        bit.add(0, -5);

        assert_eq!(bit.prefix_sum(3), 0);
    }
}
