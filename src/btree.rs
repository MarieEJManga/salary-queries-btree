
const MIN_DEGREE: usize = 2;
const MAX_KEYS: usize = 2 * MIN_DEGREE - 1;

#[derive(Debug)]
struct Node {
    keys: Vec<(i64, usize)>,
    children: Vec<Box<Node>>,
    subtree_size: usize,
}

impl Node {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            children: Vec::new(),
            subtree_size: 0,
        }
    }

    fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    fn recalculate_size(&mut self) {
        let own_size: usize = self.keys.iter().map(|(_, count)| count).sum();
        let child_size: usize = self.children.iter()
            .map(|child| child.subtree_size)
            .sum();

        self.subtree_size = own_size + child_size;
    }

    fn find_count(&self, salary: i64) -> usize {
        match self.keys.binary_search_by_key(&salary, |(key, _)| *key) {
            Ok(index) => self.keys[index].1,
            Err(index) => {
                if self.is_leaf() {
                    0
                } else {
                    self.children[index].find_count(salary)
                }
            }
        }
    }

    fn insert_non_full(&mut self, salary: i64) {
        match self.keys.binary_search_by_key(&salary, |(key, _)| *key) {
            Ok(index) => {
                self.keys[index].1 += 1;
                self.recalculate_size();
                return;
            }
            Err(mut index) => {
                if self.is_leaf() {
                    self.keys.insert(index, (salary, 1));
                    self.recalculate_size();
                    return;
                }

                if self.children[index].keys.len() == MAX_KEYS {
                    self.split_child(index);

                    if salary == self.keys[index].0 {
                        self.keys[index].1 += 1;
                        self.recalculate_size();
                        return;
                    }

                    if salary > self.keys[index].0 {
                        index += 1;
                    }
                }

                self.children[index].insert_non_full(salary);
                self.recalculate_size();
            }
        }
    }

    fn split_child(&mut self, index: usize) {
        let child = &mut self.children[index];

        let mut right = Box::new(Node::new());

        right.keys = child.keys.split_off(MIN_DEGREE);
        let median = child.keys.pop().unwrap();

        if !child.is_leaf() {
            right.children = child.children.split_off(MIN_DEGREE);
        }

        child.recalculate_size();
        right.recalculate_size();

        self.keys.insert(index, median);
        self.children.insert(index + 1, right);

        self.recalculate_size();
    }

    fn find_predecessor(&self) -> (i64, usize) {
        let mut current = self;
        while !current.is_leaf() {
            current = &current.children[current.children.len() - 1];
        }
        *current.keys.last().unwrap()
    }

    fn find_successor(&self) -> (i64, usize) {
        let mut current = self;
        while !current.is_leaf() {
            current = &current.children[0];
        }
        current.keys[0]
    }

    fn merge(&mut self, index: usize) {
        let separator = self.keys.remove(index);
        let mut right = self.children.remove(index + 1);
        let left = &mut self.children[index];

        left.keys.push(separator);
        left.keys.append(&mut right.keys);
        left.children.append(&mut right.children);

        left.recalculate_size();
        self.recalculate_size();
    }

    fn borrow_from_previous(&mut self, index: usize) {
        let (left, right) = self.children.split_at_mut(index);
        let sibling = &mut left[index - 1];
        let child = &mut right[0];

        child.keys.insert(0, self.keys[index - 1]);

        if !sibling.is_leaf() {
            child.children.insert(0, sibling.children.pop().unwrap());
        }

        self.keys[index - 1] = sibling.keys.pop().unwrap();

        sibling.recalculate_size();
        child.recalculate_size();
        self.recalculate_size();
    }

    fn borrow_from_next(&mut self, index: usize) {
        let (left, right) = self.children.split_at_mut(index + 1);
        let child = &mut left[index];
        let sibling = &mut right[0];

        child.keys.push(self.keys[index]);

        if !sibling.is_leaf() {
            child.children.push(sibling.children.remove(0));
        }

        self.keys[index] = sibling.keys.remove(0);

        sibling.recalculate_size();
        child.recalculate_size();
        self.recalculate_size();
    }

    fn fill(&mut self, index: usize) {
        if index > 0
            && self.children[index - 1].keys.len() >= MIN_DEGREE
        {
            self.borrow_from_previous(index);
        } else if index < self.keys.len()
            && self.children[index + 1].keys.len() >= MIN_DEGREE
        {
            self.borrow_from_next(index);
        } else if index < self.keys.len() {
            self.merge(index);
        } else {
            self.merge(index - 1);
        }
    }

    fn remove_from_leaf(&mut self, index: usize) {
        self.keys.remove(index);
        self.recalculate_size();
    }

    fn remove_from_non_leaf(&mut self, index: usize) {
        let key = self.keys[index].0;

        if self.children[index].keys.len() >= MIN_DEGREE {
            let predecessor = self.children[index].find_predecessor();
            self.keys[index] = predecessor;
            self.children[index].remove_key(predecessor.0);
        } else if self.children[index + 1].keys.len() >= MIN_DEGREE {
            let successor = self.children[index + 1].find_successor();
            self.keys[index] = successor;
            self.children[index + 1].remove_key(successor.0);
        } else {
            self.merge(index);
            self.children[index].remove_key(key);
        }

        self.recalculate_size();
    }

    fn remove_key(&mut self, key: i64) -> bool {
        let index = self.keys.partition_point(|(k, _)| *k < key);

        if index < self.keys.len() && self.keys[index].0 == key {
            if self.is_leaf() {
                self.remove_from_leaf(index);
            } else {
                self.remove_from_non_leaf(index);
            }
            return true;
        }

        if self.is_leaf() {
            return false;
        }

        let last_child = index == self.keys.len();

        if self.children[index].keys.len() < MIN_DEGREE {
            self.fill(index);
        }

        let child_index = if last_child && index > self.keys.len() {
            index - 1
        } else {
            index
        };

        let removed = self.children[child_index].remove_key(key);
        self.recalculate_size();
        removed
    }

    /// Count all stored values strictly smaller than salary.
    fn count_less_than(&self, salary: i64) -> usize {
        let mut total = 0;

        for (index, &(key, count)) in self.keys.iter().enumerate() {
            if key >= salary {
                if !self.is_leaf() {
                    total += self.children[index].count_less_than(salary);
                }
                return total;
            }

            if !self.is_leaf() {
                total += self.children[index].subtree_size;
            }
            total += count;
        }

        if !self.is_leaf() {
            total += self.children[self.keys.len()].count_less_than(salary);
        }

        total
    }

    /// Count all stored values less than or equal to salary.
    fn count_less_equal(&self, salary: i64) -> usize {
        let mut total = 0;

        for (index, &(key, count)) in self.keys.iter().enumerate() {
            if key > salary {
                if !self.is_leaf() {
                    total += self.children[index].count_less_equal(salary);
                }
                return total;
            }

            if !self.is_leaf() {
                total += self.children[index].subtree_size;
            }
            total += count;
        }

        if !self.is_leaf() {
            total += self.children[self.keys.len()].count_less_equal(salary);
        }

        total
    }
}



pub struct BTreeMultiset {
    root: Box<Node>,
}

impl BTreeMultiset {
    pub fn new() -> Self {
        Self {
            root: Box::new(Node::new()),
        }
    }

    pub fn len(&self) -> usize {
        self.root.subtree_size
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn count(&self, salary: i64) -> usize {
        self.root.find_count(salary)
    }

    /// Count salaries in the inclusive range [low, high].
    pub fn range_count(&self, low: i64, high: i64) -> usize {
        if low > high {
            return 0;
        }

        self.root.count_less_equal(high) - self.root.count_less_than(low)
    }

    pub fn insert(&mut self, salary: i64) {
        if self.root.keys.len() == MAX_KEYS {
            let old_root = std::mem::replace(
                &mut self.root,
                Box::new(Node::new()),
            );

            self.root.children.push(old_root);
            self.root.split_child(0);
        }

        self.root.insert_non_full(salary);
    }

    /// Remove one occurrence of a salary. Returns false if absent.
    pub fn remove(&mut self, salary: i64) -> bool {
        let frequency = self.root.find_count(salary);

        if frequency == 0 {
            return false;
        }

        if frequency > 1 {
            Self::decrease_frequency(&mut self.root, salary);
            return true;
        }

        let removed = self.root.remove_key(salary);

        if self.root.keys.is_empty() && !self.root.is_leaf() {
            self.root = self.root.children.remove(0);
        }

        removed
    }

    fn decrease_frequency(node: &mut Node, salary: i64) {
        match node.keys.binary_search_by_key(&salary, |(key, _)| *key) {
            Ok(index) => node.keys[index].1 -= 1,
            Err(index) => Self::decrease_frequency(&mut node.children[index], salary),
        }

        node.recalculate_size();
    }
}

impl Default for BTreeMultiset {
    fn default() -> Self {
        Self::new()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_search() {
        let mut tree = BTreeMultiset::new();

        tree.insert(10);
        tree.insert(20);
        tree.insert(5);

        assert_eq!(tree.count(10), 1);
        assert_eq!(tree.count(20), 1);
        assert_eq!(tree.count(5), 1);
        assert_eq!(tree.count(15), 0);
        assert_eq!(tree.len(), 3);
    }

    #[test]
    fn test_duplicate_salaries() {
        let mut tree = BTreeMultiset::new();

        tree.insert(10);
        tree.insert(10);
        tree.insert(10);
        tree.insert(20);

        assert_eq!(tree.count(10), 3);
        assert_eq!(tree.count(20), 1);
        assert_eq!(tree.len(), 4);
    }

    #[test]
    fn test_node_splitting() {
        let mut tree = BTreeMultiset::new();

        for value in 1..=20 {
            tree.insert(value);
        }

        assert_eq!(tree.len(), 20);

        for value in 1..=20 {
            assert_eq!(tree.count(value), 1);
        }
    }

    #[test]
    fn test_descending_insertion() {
        let mut tree = BTreeMultiset::new();

        for value in (1..=30).rev() {
            tree.insert(value);
        }

        assert_eq!(tree.len(), 30);

        for value in 1..=30 {
            assert_eq!(tree.count(value), 1);
        }
    }

    #[test]
    fn test_remove_duplicate_salaries() {
        let mut tree = BTreeMultiset::new();

        tree.insert(10);
        tree.insert(10);
        tree.insert(10);

        assert!(tree.remove(10));
        assert_eq!(tree.count(10), 2);
        assert_eq!(tree.len(), 2);

        assert!(tree.remove(10));
        assert_eq!(tree.count(10), 1);

        assert!(tree.remove(10));
        assert_eq!(tree.count(10), 0);
        assert!(tree.is_empty());

        assert!(!tree.remove(10));
    }

    #[test]
    fn test_remove_many_keys_and_shrink_root() {
        let mut tree = BTreeMultiset::new();

        for value in 1..=100 {
            tree.insert(value);
        }

        // Remove all even values.
        for value in (2..=100).step_by(2) {
            assert!(tree.remove(value));
        }

        assert_eq!(tree.len(), 50);

        for value in 1..=100 {
            let expected = if value % 2 == 0 { 0 } else { 1 };
            assert_eq!(tree.count(value), expected);
        }

        // Remove the remaining odd values.
        for value in (1..=100).step_by(2) {
            assert!(tree.remove(value));
        }

        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
    }

    #[test]
    fn test_remove_in_descending_order() {
        let mut tree = BTreeMultiset::new();

        for value in 1..=80 {
            tree.insert(value);
        }

        for value in (1..=80).rev() {
            assert!(tree.remove(value));
        }

        assert!(tree.is_empty());
    }

    #[test]
    fn test_remove_missing_salary() {
        let mut tree = BTreeMultiset::new();

        tree.insert(10);
        tree.insert(20);

        assert!(!tree.remove(15));
        assert_eq!(tree.len(), 2);
        assert_eq!(tree.count(10), 1);
        assert_eq!(tree.count(20), 1);
    }


    #[test]
    fn test_range_count_basic() {
        let mut tree = BTreeMultiset::new();

        for salary in [2, 4, 6, 8, 10] {
            tree.insert(salary);
        }

        assert_eq!(tree.range_count(4, 8), 3);
        assert_eq!(tree.range_count(1, 10), 5);
        assert_eq!(tree.range_count(5, 7), 1);
        assert_eq!(tree.range_count(11, 20), 0);
    }

    #[test]
    fn test_range_count_with_duplicates() {
        let mut tree = BTreeMultiset::new();

        for salary in [5, 5, 5, 10, 10, 15] {
            tree.insert(salary);
        }

        assert_eq!(tree.range_count(5, 10), 5);
        assert_eq!(tree.range_count(6, 14), 2);
        assert_eq!(tree.range_count(15, 15), 1);
    }

    #[test]
    fn test_range_count_empty_and_invalid_ranges() {
        let tree = BTreeMultiset::new();

        assert_eq!(tree.range_count(1, 10), 0);
        assert_eq!(tree.range_count(10, 1), 0);
    }

    #[test]
    fn test_range_count_after_deletions() {
        let mut tree = BTreeMultiset::new();

        for salary in 1..=20 {
            tree.insert(salary);
        }

        for salary in [3, 5, 7, 9, 11] {
            tree.remove(salary);
        }

        assert_eq!(tree.range_count(1, 10), 6);
        assert_eq!(tree.range_count(11, 20), 9);
        assert_eq!(tree.range_count(3, 11), 4);
    }


    #[test]
    fn test_mixed_operations_against_reference() {
        let mut tree = BTreeMultiset::new();
        let mut reference: Vec<i64> = Vec::new();
        let mut seed: u64 = 123456789;

        for _ in 0..2000 {
            seed = seed.wrapping_mul(6364136223846793005)
                       .wrapping_add(1);

            let value = ((seed >> 32) % 101) as i64 - 50;

            match seed % 3 {
                0 => {
                    tree.insert(value);
                    reference.push(value);
                }
                1 => {
                    let position = reference.iter().position(|&x| x == value);
                    let expected = position.is_some();

                    if let Some(index) = position {
                        reference.remove(index);
                    }

                    assert_eq!(tree.remove(value), expected);
                }
                _ => {
                    let other = ((seed >> 16) % 101) as i64 - 50;
                    let low = value.min(other);
                    let high = value.max(other);

                    let expected = reference.iter()
                        .filter(|&&x| x >= low && x <= high)
                        .count();

                    assert_eq!(tree.range_count(low, high), expected);
                }
            }

            assert_eq!(tree.len(), reference.len());
        }
    }

}
