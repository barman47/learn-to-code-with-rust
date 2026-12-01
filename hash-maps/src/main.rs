use std::collections::HashMap;

fn main() {
    let ketchup: Vec<&str> = vec!["French Fries", "Burgers", "Hot Dogs"];
    let mayonnaise: Vec<&str> = vec!["Sandwiches", "Burgers", "Coleslaw"];

    let mut sauces_to_meals: HashMap<&str, Vec<&str>> =
        HashMap::from([("ketchup", ketchup), ("Mayonnaise", mayonnaise)]);
    sauces_to_meals.insert("Mustard", vec!["Hot dog", "Burgers", "Pretzels"]);

    match sauces_to_meals.remove("Mayonnaise") {
        Some(value) => println!("{value:#?}"),
        None => println!("Mayonnaise not found"),
    }

    match sauces_to_meals.get("Mustard") {
        Some(value) => println!("{value:#?}"),
        None => println!("Mustard not found"),
    }

    sauces_to_meals
        .entry("Soy Sauce")
        .or_insert(vec!["Sushi", "Dumplings"]);

    println!("{sauces_to_meals:#?}");
}
