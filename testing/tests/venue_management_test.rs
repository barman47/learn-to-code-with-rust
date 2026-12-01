use pretty_assertions::assert_eq;
use rstest::{fixture, rstest};

use testing::attractions::{MovieTheater, Musuem};
use testing::management::VenueManagement;

#[fixture]
fn musuem_with_three_paintings() -> Musuem {
    let mut musuem = Musuem::new();
    musuem.buy_painting("Mona Lisa");
    musuem.buy_painting("The Starry Night");
    musuem.buy_painting("Girl with. a Pearl Earring");
    musuem
}

#[fixture]
fn musuem_management(musuem_with_three_paintings: Musuem) -> VenueManagement<Musuem> {
    VenueManagement::new(musuem_with_three_paintings)
}

#[fixture]
fn movie_theater_with_one_movie() -> MovieTheater {
    let mut movie_theater = MovieTheater::new();
    movie_theater.add_movie("Titanic");
    movie_theater
}

#[fixture]
fn movie_theater_management(
    movie_theater_with_one_movie: MovieTheater,
) -> VenueManagement<MovieTheater> {
    VenueManagement::new(movie_theater_with_one_movie)
}

#[rstest]
fn venue_management_interacts_with_musuem_venue(musuem_with_three_paintings: Musuem) {
    let mut venue_mgmt = VenueManagement::new(musuem_with_three_paintings);
    venue_mgmt.make_money();

    assert_eq!(venue_mgmt.venue.paintings.len(), 3);
    assert_eq!(venue_mgmt.venue.revenue, 35);
}

#[rstest]
fn venue_management_interacts_with_movie_theater_venue(
    mut movie_theater_management: VenueManagement<MovieTheater>,
) {
    movie_theater_management.make_money();
    assert_eq!(movie_theater_management.venue.sales, 15);
}
