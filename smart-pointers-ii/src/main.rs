use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
struct Photo {
    title: String,
    likes: Cell<usize>,
    tags: RefCell<Vec<String>>,
}

impl Photo {
    fn new(title: String) -> Self {
        Self {
            title,
            likes: Cell::new(0),
            tags: RefCell::new(vec![]),
        }
    }

    fn like(&self) {
        self.likes.set(self.likes.get() + 1);
    }

    fn add_tag(&self, tag: String) {
        self.tags.borrow_mut().push(tag);
    }
}

#[derive(Debug)]
struct Album {
    name: String,
    photos: Vec<Rc<Photo>>,
}

impl Album {
    fn new(name: String) -> Self {
        Self {
            name,
            photos: vec![],
        }
    }

    fn add_photo(&mut self, photo: Rc<Photo>) {
        // self.photos.push(photo);
        self.photos.push(photo);
    }

    fn total_likes(&self) -> usize {
        self.photos
            .iter()
            .fold(0, |acc, photo| acc + photo.likes.get())
    }
}

fn main() {
    let sunset = Rc::new(Photo::new(String::from("Sunset")));
    let mountain = Rc::new(Photo::new(String::from("Mountain")));
    let mut vacation = Album::new(String::from("Vaction"));

    vacation.add_photo(Rc::clone(&sunset));
    vacation.add_photo(Rc::clone(&mountain));

    let mut favourites = Album::new(String::from("Favourites"));
    favourites.add_photo(Rc::clone(&sunset));

    sunset.like();
    sunset.like();

    mountain.like();

    sunset.add_tag(String::from("beach"));

    mountain.add_tag(String::from("hiking"));

    println!("Sunset strong count: {}", Rc::strong_count(&sunset));
    println!("Mountain strong count: {}", Rc::strong_count(&mountain));

    println!("Vacation Likes: {:#?}", vacation.total_likes());
    println!("Favourites Likes: {:#?}", favourites.total_likes());

    println!("Sunset Photo Tags: {:#?}", sunset);
    println!("Mountain Photo Tags: {:#?}", mountain);
}
