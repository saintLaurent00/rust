// EXERCICE 3: Pipeline de données — Chaînage d'itérateurs
// Équivalent Python: sum(x*3 for x in data if x > 0 and (x*3) % 2 == 0)

fn process_pipeline(data: &Vec<i32>) -> i32 {
    data.iter()
        .copied()              // &i32 → i32
        .filter(|x| *x > 0)   // Garde les positifs
        .map(|x| x * 3)        // Multiplie par 3
        .filter(|x| x % 2 == 0) // Garde les pairs
        .sum()                 // Somme finale
}

fn main() {
    let data = vec![-5, 2, 7, 4, -1, 8, 3, 6];
    let result = process_pipeline(&data);
    println!("Résultat pipeline: {}", result); // 36
}
