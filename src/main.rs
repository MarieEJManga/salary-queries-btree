fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let output = salary_queries_btree::solver::solve_fenwick(&input);
    print!("{}", output);
}
