
use std::io::{self, Read};

struct FenwickTree {
    tree: Vec<i64>,
}

impl FenwickTree {
    fn new(size: usize) -> Self {
        Self {
            tree: vec![0; size + 1],
        }
    }

    fn add(&mut self, index: usize, delta: i64) {
        let mut i = index + 1;

        while i < self.tree.len() {
            self.tree[i] += delta;
            i += i & (!i + 1);
        }
    }

    fn prefix_sum(&self, end: usize) -> i64 {
        let mut i = end;
        let mut sum = 0;

        while i > 0 {
            sum += self.tree[i];
            i &= i - 1;
        }

        sum
    }

    fn range_sum(&self, left: usize, right: usize) -> i64 {
        self.prefix_sum(right) - self.prefix_sum(left)
    }
}

enum Operation {
    Update(usize, i64),
    Count(i64, i64),
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut tokens = input.split_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let q: usize = tokens.next().unwrap().parse().unwrap();

    let mut salaries: Vec<i64> = (0..n)
        .map(|_| tokens.next().unwrap().parse().unwrap())
        .collect();

    let mut operations = Vec::with_capacity(q);
    let mut coordinates = salaries.clone();

    for _ in 0..q {
        let kind = tokens.next().unwrap();

        if kind == "!" {
            let employee: usize = tokens.next().unwrap().parse().unwrap();
            let salary: i64 = tokens.next().unwrap().parse().unwrap();

            operations.push(Operation::Update(employee - 1, salary));
            coordinates.push(salary);
        } else {
            let low: i64 = tokens.next().unwrap().parse().unwrap();
            let high: i64 = tokens.next().unwrap().parse().unwrap();

            operations.push(Operation::Count(low, high));
        }
    }

    coordinates.sort_unstable();
    coordinates.dedup();

    let mut fenwick = FenwickTree::new(coordinates.len());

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

    print!("{}", output);
}
