// EXERCICE 2: Struct + Itérateurs avancés
// Concept: struct remplace le dict Python

#[derive(Debug)]
struct DataAnalysis {
    mean:       f64,
    max_val:    i32,
    min_val:    i32,
    above_mean: Vec<i32>,
}

fn analyze_data(numbers: &Vec<i32>) -> DataAnalysis {
    // Cast explicite i32 → f64 pour la division
    let mean: f64 = numbers.iter().sum::<i32>() as f64
                    / numbers.len() as f64;

    // max/min retournent Option<&i32> → unwrap() extrait la valeur
    let max_val: i32 = *numbers.iter().max().unwrap();
    let min_val: i32 = *numbers.iter().min().unwrap();

    // filter + copied() pour avoir Vec<i32> au lieu de Vec<&i32>
    let above_mean: Vec<i32> = numbers
        .iter()
        .filter(|x| **x as f64 > mean)
        .copied()
        .collect();

    DataAnalysis { mean, max_val, min_val, above_mean }
}

fn main() {
    let data = vec![10, 25, 3, 47, 8, 15, 32];
    let result = analyze_data(&data);

    println!("{:#?}", result);
    println!("Moyenne : {:.2}", result.mean);
    println!("Max     : {}", result.max_val);
    println!("Min     : {}", result.min_val);
    println!("Above   : {:?}", result.above_mean);
}
