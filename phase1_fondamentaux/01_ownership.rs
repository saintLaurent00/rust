// CONCEPT: Ownership — La règle fondamentale de Rust
// Chaque valeur a UN SEUL propriétaire

fn main() {
    // RÈGLE 1: Un seul propriétaire
    let s1 = String::from("hello");

    // RÈGLE 2: Move — s1 n'existe plus après ça
    let s2 = s1;
    // println!("{}", s1); // ❌ ERREUR: s1 a été moved

    // RÈGLE 3: Clone si tu veux copier
    let s3 = s2.clone();
    println!("{} {}", s2, s3); // ✅ Les deux fonctionnent

    // RÈGLE 4: Scope — libération automatique (pas de GC !)
    {
        let s4 = String::from("world");
        println!("{}", s4); // ✅ valide ici
    } // s4 libéré ICI automatiquement
    // println!("{}", s4); // ❌ s4 n'existe plus
}
