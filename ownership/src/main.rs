fn main() {
    let mut value = start_trip();
    visit_philadelphia(&mut value);
    visit_new_york(&mut value);
    visit_boston(&mut value);
    show_itinerary(&value);
}

fn start_trip() -> String {
    String::from("The plan is...")
}

fn visit_philadelphia(value: &mut String) {
    value.push_str(" Philadephia and ");
}

fn visit_new_york(value: &mut String) {
    value.push_str(" New York and ");
}

fn visit_boston(value: &mut String) {
    value.push_str(" Boston.");
}

fn show_itinerary(value: &String) {
    println!("{value}");
}
