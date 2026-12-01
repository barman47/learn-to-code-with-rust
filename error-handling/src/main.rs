use std::fs;
use std::io::{self, stdin};
use std::process;

fn main() {
    // let mut animals = vec!["Giraffe", "Monkey", "Zebra"];
    // println!("{:?}", length_of_last_element(&mut animals));
    // println!("{:?}", length_of_last_element(&mut animals));
    // println!("{:?}", length_of_last_element(&mut animals));

    match write_to_file() {
        Ok(file_name) => println!("Successfully wrote to file {file_name}"),
        Err(error) => {
            println!("There was an error: {error}");
            process::exit(1);
        }
    }
}

fn write_to_file() -> io::Result<String> {
    println!("What file would you like to write to?");
    let mut file_name = String::new();
    stdin().read_line(&mut file_name)?;

    println!("What would you like to write to the file?");
    let mut file_contents = String::new();
    stdin().read_line(&mut file_contents)?;

    fs::write(&mut file_name.trim(), file_contents.trim())?;
    Ok(file_name)
}

// fn length_of_last_element(input: &mut Vec<&str>) -> Option<usize> {
//     let last_element = input.pop()?;
//     Some(last_element.len())
// }

// fn read_file() -> Result<String, io::Error> {
//     println!("Please enter the name of the fild you'd like to read");

//     let mut input = String::new();
//     stdin().read_line(&mut input)?;

//     fs::read_to_string(input.trim())
// }
