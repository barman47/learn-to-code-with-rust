#[derive(Debug)]
struct File {
    name: String,
}

#[derive(Debug)]
struct Folder {
    name: String,
    contents: Vec<File>,
}

impl Folder {
    fn new(name: String) -> Folder {
        Folder {
            name,
            contents: Vec::new(),
        }
    }

    fn create_file(&mut self, name: String) {
        let new_file = File { name };
        self.contents.push(new_file);
    }

    fn delete_file(&mut self, index: usize) -> File {
        self.contents.remove(index)
    }

    fn get_file(&mut self, index: usize) -> Option<&File> {
        self.contents.get(index)
    }
}

fn main() {
    let mut folder = Folder::new(String::from("Documents"));
    folder.create_file("Document 1".to_string());
    folder.create_file("Document 2".to_string());
    println!("{folder:#?}");

    folder.delete_file(1);
    println!("{folder:#?}");

    let file = folder.get_file(1);

    match file {
        Some(file_name) => println!("{file_name:#?}"),
        None => println!("There was no file"),
    }
}
