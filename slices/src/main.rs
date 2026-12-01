fn main() {
    let mut cereals = [
        String::from("Cookie Crisp"),
        String::from("Cinnamon Toast Crunch"),
        String::from("Frosted Flakes"),
        String::from("Cocoa Puffs"),
        String::from("Captain Crunch"),
    ];

    let first_two = &cereals[..2];
    println!("First two: {first_two:?}");

    let mid_three = &cereals[1..4];
    println!("First two: {mid_three:?}");

    let last_three = &mut cereals[2..];
    println!("First two: {last_three:?}");
    last_three[2] = String::from("Lucky Charms");
    println!("Cereals: {cereals:?}");

    let cookie = &cereals[0][..];
    println!("Cookie: {cookie}");

    let cocoa_puffs = &cereals[3];
    let puffs = &cocoa_puffs[6..];
    println!("Puffs: {puffs}");
}
