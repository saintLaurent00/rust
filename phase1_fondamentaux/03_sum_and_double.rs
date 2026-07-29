// EXERCICE 1: Traduction Python → Rust
// Python: def sum_and_double(numbers): return sum(numbers), [x*2 for x in numbers]

fn sum_and_double(numbers: &Vec<i32>) -> (i32, Vec<i32>) {
    // sum() Python → .iter().sum() Rust
    let total: i32 = numbers.iter().sum();

    // [x*2 for x in numbers] Python → .iter().map().collect() Rust
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();

    // Retour implicite (pas de "return", pas de ";")
    (total, doubled)
}

fn main() {
    let data = vec![1, 2, 3, 4, 5];

    // Destructuring du tuple
    let (total, doubled) = sum_and_double(&data);

    println!("Total  : {}", total);
    println!("Doubled: {:?}", doubled);
}
