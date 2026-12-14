# CSES Salary Queries (1144) – B-Tree and Fenwick Tree

## Problem Description

Manage employee salaries through two operations:
- Update an employee's salary.
- Count employees whose salaries fall within an inclusive range.

Problem: https://cses.fi/problemset/task/1144/

## Implementations

### 1. Custom B-Tree Multiset

Implemented in `src/btree.rs`.

Features:
- Insertion and deletion.
- Duplicate salary frequencies.
- Subtree-size maintenance.
- Salary counting.
- Inclusive range counting.
- Node splitting, borrowing, merging and root shrinking.

### 2. Fenwick Tree

Implemented in `src/fenwick.rs`.

Uses coordinate compression and a Binary Indexed Tree to support
salary updates and efficient range-count queries.

The Fenwick Tree solution is used by `src/main.rs`.

## Testing

- 19 library unit tests passed.
- 14 official CSES integration tests passed.
- Total: 33 passed, 0 failed.

Run all tests with `cargo test`.

## Benchmarking

Criterion compares both complete solver implementations using four
workload sizes:

| Employees | Operations |
|---:|---:|
| 1,000 | 1,000 |
| 10,000 | 10,000 |
| 50,000 | 50,000 |
| 100,000 | 100,000 |

The Fenwick Tree was faster in every workload, with speed-ups
between approximately 4.09x and 4.51x.

Detailed results are documented in `BENCHMARK.md`.

Run the benchmark with:

`cargo bench --bench salary_queries`

## Technologies

- Rust
- B-Tree
- Fenwick Tree (Binary Indexed Tree)
- Coordinate compression
- Criterion
- Cargo testing framework

## CSES Submission

<https://cses.fi/problemset/result/19600054/>

**Status:** Accepted
