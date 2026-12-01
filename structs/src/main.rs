#[derive(Debug)]
struct Flight {
    origin: String,
    destination: String,
    price: f64,
    passengers: u32,
}

impl Flight {
    fn new(origin: String, destination: String, price: f64, passengers: u32) -> Self {
        Self {
            origin,
            destination,
            price,
            passengers,
        }
    }

    fn change_destination(&mut self, new_destination: String) {
        self.destination = new_destination;
    }

    fn increase_price(&mut self) {
        self.price = self.price * 1.20;
    }

    fn itinerary(&self) {
        println!("{} -> {}", self.origin, self.destination);
    }
}

fn main() {
    let mut flight = Flight::new(String::from("Abuja"), String::from("Lagos"), 30000.00, 200);
    flight.change_destination(String::from("Calabar"));
    flight.increase_price();
    flight.itinerary();
    println!("{flight:#?}");

    let new_flight = Flight {
        origin: String::from("Enugu"),
        destination: String::from("Kaduna"),
        ..flight
    };

    println!("{new_flight:#?}");
}
