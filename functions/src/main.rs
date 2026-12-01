fn main() {
    apply_to_jobs(35, "Rust Developer");
    let result = is_even(41);
    println!("{result}");

    println!("{:?}", alphabets("aardvark"));
    println!("{:?}", alphabets("zoology"));
    println!("{:?}", alphabets("zebra"));
}

fn apply_to_jobs(number: i32, title: &str) {
    println!("I'm applying to {number} {title} jobs");
}

fn is_even(number: i32) -> bool {
    return number % 2 == 0;
}

fn alphabets(text: &str) -> (bool, bool) {
    let contains_a = text.contains('a');
    let contains_z = text.contains('z');
    return (contains_a, contains_z);
}
