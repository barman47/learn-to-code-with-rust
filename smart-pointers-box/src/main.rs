use std::{error::Error, fmt::Display};

trait TextTransformer {
    fn transform(&self, text: &str) -> Result<String, Box<dyn Error>>;
}

struct WhitespaceTransformer {
    start: bool,
    end: bool,
}

#[derive(Debug)]
struct TextTransformerError;

impl Display for TextTransformerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Text cannot contain a 🍕 or be empty")
    }
}

impl Error for TextTransformerError {}

enum Case {
    Uppercase,
    Lowercase,
}

struct CaseTransformer {
    case: Case,
}

impl TextTransformer for CaseTransformer {
    fn transform(&self, text: &str) -> Result<String, Box<dyn Error>> {
        match &self.case {
            Case::Lowercase => Ok(text.to_lowercase()),
            Case::Uppercase => Ok(text.to_uppercase()),
        }
    }
}

impl TextTransformer for WhitespaceTransformer {
    fn transform(&self, text: &str) -> Result<String, Box<dyn Error>> {
        if text.contains("🍕") {
            return Err(Box::new(TextTransformerError));
        }

        let result_string = if self.end == true && self.start == true {
            text.trim()
        } else if self.end == true {
            text.trim_end()
        } else if self.start {
            text.trim_start()
        } else {
            text
        };

        if result_string.is_empty() {
            return Err(Box::new(TextTransformerError));
        }

        Ok(result_string.to_string())
    }
}

fn apply_transformations(text: String, data: Vec<Box<dyn TextTransformer>>) -> String {
    data.into_iter().fold(text, |accumulator, transformer| {
        match transformer.transform(&accumulator) {
            Ok(new_value) => new_value,
            Err(error) => {
                eprintln!("Something went wrong: {error} Moving on to next transform");
                accumulator
            }
        }
    })
}

fn main() {
    // let text = String::from("   homer simposon    ");
    // let text = String::from("    data   🍕   ");
    let text = String::from("    ");

    let pipeline: Vec<Box<dyn TextTransformer>> = vec![
        Box::new(WhitespaceTransformer {
            start: true,
            end: true,
        }),
        Box::new(CaseTransformer {
            case: Case::Uppercase,
        }),
    ];

    let transformed_text = apply_transformations(text, pipeline);
    println!("Output: {transformed_text}");
}
// 🍕
