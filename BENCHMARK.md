# Salary Queries – Benchmark Results

## 1. Objective

This benchmark compares two data structure approaches for solving
CSES Salary Queries (Problem 1144):

1. A custom B-Tree multiset.
2. A coordinate-compressed Fenwick Tree (Binary Indexed Tree).

The purpose is to compare their performance across different input sizes.

## 2. Benchmark Environment and Methodology

The benchmarks were performed using the Rust Criterion framework.

Both implementations process identical generated inputs. Each workload
contains an equal number of salary updates and range-count queries,
alternating between the two operation types.

Four workload sizes were tested:

- 1,000 employees and 1,000 operations
- 10,000 employees and 10,000 operations
- 50,000 employees and 50,000 operations
- 100,000 employees and 100,000 operations

Each benchmark used 30 samples and a target measurement time of
5 seconds.

The measurements compare the complete solver implementations,
including input parsing and the data structure operations. The Fenwick
implementation also includes coordinate compression.

## 3. Results

The following table shows Criterion's central time estimates.

| Employees | Operations | Custom B-Tree | Fenwick Tree | Fenwick Speed-up |
|---:|---:|---:|---:|---:|
| 1,000 | 1,000 | 675.45 µs | 156.26 µs | 4.32x |
| 10,000 | 10,000 | 9.2654 ms | 2.1993 ms | 4.21x |
| 50,000 | 50,000 | 65.807 ms | 16.082 ms | 4.09x |
| 100,000 | 100,000 | 168.39 ms | 37.359 ms | 4.51x |

## 4. Interpretation

The Fenwick Tree was faster than the custom B-Tree for all four
workload sizes.

At 1,000 employees and operations, the Fenwick implementation was
approximately 4.32 times faster.

At the largest tested workload, with 100,000 employees and 100,000
operations, the Fenwick implementation was approximately 4.51 times
faster.

The results show that the Fenwick Tree maintained a consistent
performance advantage as the input size increased.

The Fenwick Tree benefits from coordinate compression and efficient
array-based prefix-sum operations. The custom B-Tree supports dynamic
insertion, deletion, duplicate frequencies, and range counting, but
its pointer-based node operations introduce additional overhead.

These results apply to the generated workload and benchmark
environment; different input distributions may produce different
performance results.

## 5. Conclusion

Both implementations solve the Salary Queries problem, but the
Fenwick Tree achieved better execution times across all tested
workload sizes.

Therefore, the Fenwick Tree implementation was selected for the
CSES submission, while the custom B-Tree implementation was retained
to demonstrate the B-Tree data structure and provide an alternative
solution for comparison.

The multi-size benchmark also demonstrates why algorithm performance
should be evaluated using different input sizes rather than relying
on a single test case.
