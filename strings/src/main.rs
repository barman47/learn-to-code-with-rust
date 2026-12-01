use std::io;

fn make_money(text: &mut String) -> String {
    text.push_str("$$$");
    text.to_string()
}

fn trim_and_capitalize(text: &str) -> String {
    text.trim().to_uppercase()
}

fn elements(text: &str) -> Vec<&str> {
    text.split('!').collect::<Vec<&str>>()
}

fn get_identity() -> String {
    let mut first_name = String::new();
    let mut last_name = String::new();
    println!("What is your first name?");

    io::stdin()
        .read_line(&mut first_name)
        .expect("Unable to read first name");
    println!("What is your last name?");
    io::stdin()
        .read_line(&mut last_name)
        .expect("Unable to read last_name name");
    format!("{} {}", first_name.trim(), last_name.trim())
}

fn main() {
    let money = make_money(&mut "500".to_string());
    println!("{money}");

    let trimmed_uppercase = trim_and_capitalize("        Hello, World!      ");
    println!("{trimmed_uppercase}");

    let the_elements = elements("Gold!Silver!Platinum!");
    println!("{the_elements:?}");

    let full_name = get_identity();
    println!("{full_name}");
}
