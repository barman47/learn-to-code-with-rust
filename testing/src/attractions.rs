pub trait TicketSeller {
    fn sell_ticket(&mut self);
}

#[derive(Debug, PartialEq, Eq)]
pub struct Musuem {
    pub paintings: Vec<String>,
    pub revenue: u32,
}

impl Musuem {
    const MAXIMUM_CAPACITY: usize = 3;

    /// Creates a new Musuem instance.
    ///
    /// # Examples
    /// ```
    /// use testing::attractions::Musuem;
    ///
    /// let musuem = Musuem::new();
    /// let empty_vec: Vec<String> = Vec::new();
    /// assert_eq!(musuem.paintings, empty_vec);
    /// assert_eq!(musuem.revenue, 0);
    /// ```
    pub fn new() -> Self {
        Self {
            paintings: vec![],
            revenue: 0,
        }
    }

    /// Buys a painting for the Musuem
    ///
    /// #Examples
    /// ```
    /// use testing::attractions::Musuem;
    ///
    /// let mut musuem = Musuem::new();
    /// musuem.buy_painting("Mona Lisa");;
    /// assert_eq!(musuem.paintings, vec!["Mona Lisa".to_string()]);
    /// ```
    pub fn buy_painting(&mut self, painting: &str) {
        if self.paintings.len() >= Self::MAXIMUM_CAPACITY {
            panic!("Musuem does not have storage space for another painting");
        }

        self.paintings.push(painting.to_string());
    }

    fn has_impressive_collection(&self) -> bool {
        self.paintings.len() > 2
    }
}

impl TicketSeller for Musuem {
    fn sell_ticket(&mut self) {
        if self.has_impressive_collection() {
            self.revenue += 35;
        } else {
            self.revenue += 25;
        }
    }
}

#[derive(Debug)]
pub struct MovieTheater {
    pub movies: Vec<String>,
    pub sales: u32,
}

impl MovieTheater {
    pub fn new() -> Self {
        Self {
            movies: vec![],
            sales: 0,
        }
    }

    pub fn add_movie(&mut self, movie: &str) {
        self.movies.push(movie.to_string());
    }
}

impl TicketSeller for MovieTheater {
    fn sell_ticket(&mut self) {
        self.sales += 15;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::pretty_assertions::{assert_eq, assert_ne};

    #[test]
    fn print_success() {
        println!("Success inside the function");
        assert!(true);
    }

    #[test]
    fn musuem_sells_ticket_to_increase_revenue() -> Result<(), String> {
        let mut musuem = Musuem::new();
        musuem.sell_ticket();
        assert_ne!(musuem.revenue, 0);

        if musuem.revenue == 25 {
            Ok(())
        } else {
            Err(String::from(
                "The revenue from selling one ticket did not match expectations",
            ))
        }
    }

    #[test]
    fn musuem_with_impressive_art_collection_charges_more_for_admission() {
        let mut musuem = Musuem::new();
        musuem.buy_painting("Mona Lisa");
        musuem.buy_painting("The Starry Night");
        musuem.buy_painting("Girl with. a Pearl Earring");

        musuem.sell_ticket();
        assert_eq!(musuem.revenue, 35);
    }

    #[test]
    fn musuem_can_sell_multiple_tickets() {
        let mut musuem = Musuem::new();
        musuem.sell_ticket();
        musuem.sell_ticket();

        assert_eq!(musuem.revenue, 50);
    }

    #[test]
    fn musuem_can_have_impressive_art_collect() -> Result<(), String> {
        let mut musuem = Musuem::new();
        musuem.buy_painting("Mona Lisa");
        musuem.buy_painting("The Starry Night");
        musuem.buy_painting("Girl with a Pearl Earring");

        if musuem.has_impressive_collection() {
            Ok(())
        } else {
            Err(String::from(
                "The musuem did not have am impressive collection despite having more than 2 paintings",
            ))
        }
    }

    #[test]
    #[should_panic(expected = "storage space")]
    fn musuem_prohibits_adding_painting_when_capacity_has_been_reached() {
        let mut musuem = Musuem::new();
        musuem.buy_painting("Mona Lisa");
        musuem.buy_painting("The Starry Night");
        musuem.buy_painting("Girl with a Pearl Earring");
        musuem.buy_painting("Water Lillies");
    }
    #[test]
    #[ignore]
    fn new_musuems_are_equal() {
        let musuem1 = Musuem::new();
        let musuem2 = Musuem::new();
        assert_eq!(
            musuem1, musuem2,
            "Two new musuem instances were not found to be equal: {musuem1:?} // {musuem2:?}"
        );
    }
}
