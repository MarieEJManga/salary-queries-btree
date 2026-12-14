use crate::btree::BTreeMultiset;
use crate::fenwick::FenwickTree;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Update(usize, i64),
    Count(i64, i64),
}

fn parse_input(input: &str) -> (Vec<i64>, Vec<Operation>) {
    let mut tokens = input.split_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();

    let salaries: Vec<i64> = (0..n)
        .map(|_| tokens.next().unwrap().parse().unwrap())
        .collect();

    let mut operations = Vec::with_capacity(q);

    for _ in 0..q {
        let operation = tokens.next().unwrap();

        if operation == "!" {
            let k: usize = tokens.next().unwrap().parse().unwrap();
            let x: i64 = tokens.next().unwrap().parse().unwrap();

            operations.push(Operation::Update(k - 1, x));
        } else {
            let a: i64 = tokens.next().unwrap().parse().unwrap();
            let b: i64 = tokens.next().unwrap().parse().unwrap();

            operations.push(Operation::Count(a, b));
        }
    }

    (salaries, operations)
}

/// Salary Queries using an augmented custom B-Tree.
pub fn solve_btree(input: &str) -> String {
    let (mut salaries, operations) = parse_input(input);

    let mut tree = BTreeMultiset::new();

    for &salary in &salaries {
        tree.insert(salary);
    }

    let mut output = String::new();

    for operation in operations {
        match operation {
            Operation::Update(index, new_salary) => {
                let old_salary = salaries[index];

                tree.remove(old_salary);
                tree.insert(new_salary);

                salaries[index] = new_salary;
            }

            Operation::Count(low, high) => {
                let answer = tree.range_count(low, high);
                output.push_str(&format!("{}\n", answer));
            }
        }
    }

    output
}

/// Salary Queries using coordinate compression and a Fenwick Tree.
pub fn solve_fenwick(input: &str) -> String {
    let (mut salaries, operations) = parse_input(input);

    // Collect every salary value that can occur.
    let mut coordinates = salaries.clone();

    for operation in &operations {
        if let Operation::Update(_, salary) = operation {
            coordinates.push(*salary);
        }
    }

    coordinates.sort_unstable();
    coordinates.dedup();

    let mut fenwick = FenwickTree::new(coordinates.len());

    // Insert initial salaries.
    for &salary in &salaries {
        let index = coordinates.binary_search(&salary).unwrap();
        fenwick.add(index, 1);
    }

    let mut output = String::new();

    for operation in operations {
        match operation {
            Operation::Update(employee, new_salary) => {
                let old_salary = salaries[employee];

                let old_index = coordinates.binary_search(&old_salary).unwrap();
                let new_index = coordinates.binary_search(&new_salary).unwrap();

                fenwick.add(old_index, -1);
                fenwick.add(new_index, 1);

                salaries[employee] = new_salary;
            }

            Operation::Count(low, high) => {
                if low > high {
                    output.push_str("0\n");
                    continue;
                }

                let left = coordinates.partition_point(|&x| x < low);
                let right = coordinates.partition_point(|&x| x <= high);

                let answer = fenwick.range_sum(left, right);
                output.push_str(&format!("{}\n", answer));
            }
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
10 10
7 9 10 2 8 3 4 7 1 6
? 2 2
? 1 8
? 9 10
? 3 10
? 1 9
? 4 10
? 2 4
? 1 6
? 1 1
? 6 9
";

    const EXPECTED: &str = "\
1
8
2
8
9
7
3
5
1
5
";

    #[test]
    fn test_btree_sample() {
        assert_eq!(solve_btree(SAMPLE), EXPECTED);
    }

    #[test]
    fn test_fenwick_sample() {
        assert_eq!(solve_fenwick(SAMPLE), EXPECTED);
    }

    #[test]
    fn test_both_algorithms_after_updates() {
        let input = "\
5 7
3 7 2 2 9
? 2 7
! 2 2
? 2 2
! 5 1
? 1 3
! 1 9
? 8 10
";

        let expected = "4\n3\n5\n1\n";

        assert_eq!(solve_btree(input), expected);
        assert_eq!(solve_fenwick(input), expected);
    }
}
