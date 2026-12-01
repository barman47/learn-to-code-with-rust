const TOUCHDOWN_POINTS: i32 = 6;

fn main() {
    let season: &str = "rainy season";
    let points_scored: i32 = 28;
    let mut points_scored = 35;
    let event_time = "06:00";
    let event_time = 6;

    println!(
        "My favourite season is {}. The points scored is {} points. The event time is {} O'Clock.",
        season, points_scored, event_time
    );

    #[allow(unused_variables)]
    let favourite_beverage = "Vartely";
}
