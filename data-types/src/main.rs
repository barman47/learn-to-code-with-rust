fn main() {
    let number: i32 = 1_3337;
    let _number_i16 = number as i16;

    let height: f64 = 1.733333333;
    println!("{height:.3}");

    let with_milk = true;
    let with_sugar = true;
    let _is_my_type_off_coffee = with_milk && with_sugar;
    let is_acceptable_coffee = with_milk || with_sugar;

    let days: [i8; 4] = [2, 4, 6, 8];
    println!("{days:#?}");

    let values = (number, height, is_acceptable_coffee, days);
    dbg!(values);
}
