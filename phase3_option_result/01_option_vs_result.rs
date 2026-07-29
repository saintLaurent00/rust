// CONCEPT: Option<T> vs Result<T, E>
// Option → valeur ABSENTE ou PRÉSENTE (null safety)
// Result → opération RÉUSSIE ou ÉCHOUÉE (error handling)

// ──────────────────────────────────────
// PARTIE 1: Result<T,E> — safe_sum
// ──────────────────────────────────────
fn safe_sum(data: &Vec<&str>) -> i32 {
    let mut total = 0;

    for x in data {
        match x.parse::<i32>() {
            Ok(nombre) => total += nombre,
            Err(_)     => println!("⚠️  Donnée ignorée: '{}'", x),
        }
    }
    total
}

// Version pro avec filter_map
fn safe_sum_pro(data: &Vec<&str>) -> i32 {
    data.iter()
        .filter_map(|x| x.parse::<i32>().ok()) // Err → None (ignoré)
        .sum()
}

// ──────────────────────────────────────
// PARTIE 2: Option<T> — valeurs absentes
// ──────────────────────────────────────
struct User {
    name: String,
    age:  Option<i32>, // L'âge peut être absent
}

fn total_age(users: &Vec<User>) -> i32 {
    users.iter()
        .map(|u| u.age.unwrap_or(0)) // None → 0
        .sum()
}

fn main() {
    // ── Result ──
    let data = vec!["10", "20", "oops", "40"];

    println!("=== safe_sum (match) ===");
    let total = safe_sum(&data);
    println!("Total: {}\n", total); // 70

    println!("=== safe_sum_pro (filter_map) ===");
    let total_pro = safe_sum_pro(&data);
    println!("Total: {}\n", total_pro); // 70

    // ── Option ──
    println!("=== Option: âges utilisateurs ===");
    let users = vec![
        User { name: String::from("Alice"),   age: Some(25) },
        User { name: String::from("Bob"),     age: None     },
        User { name: String::from("Charlie"), age: Some(30) },
    ];

    for u in &users {
        match &u.age {
            Some(age) => println!("{}: {} ans", u.name, age),
            None      => println!("{}: âge inconnu", u.name),
        }
    }

    println!("Total âges: {}", total_age(&users)); // 55
}
