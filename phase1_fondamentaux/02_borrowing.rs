// CONCEPT: Borrowing — Emprunter sans posséder
// & = emprunt immutable (lecture seule)
// &mut = emprunt mutable (lecture + écriture)

fn lecture(data: &Vec<i32>) {
    // ✅ Peut lire
    println!("Longueur: {}", data.len());
    // data.push(4); // ❌ INTERDIT — emprunt immutable
}

fn modification(data: &mut Vec<i32>) {
    // ✅ Peut modifier
    data.push(99);
}

fn main() {
    let mut numbers = vec![1, 2, 3];

    // Plusieurs emprunts immutables simultanés: ✅
    let r1 = &numbers;
    let r2 = &numbers;
    println!("{:?} {:?}", r1, r2);

    // Un seul emprunt mutable à la fois
    modification(&mut numbers);
    println!("{:?}", numbers); // [1, 2, 3, 99]

    lecture(&numbers);
}
