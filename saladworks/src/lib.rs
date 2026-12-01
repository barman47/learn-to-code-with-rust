/*
We're running a salad restaurant! You discover some starter
code from a previous developer working at the company. The
code  includes:
- A Vegetable enum
- A Protein enum
- A Dressing enum

Our next goal is to build a Salad struct. Each Salad will
have a 'protein', 'vegetables', and a 'dressing' field. A
Salad can store 1 protein, any number of vegetables, and
1 dressing. Use a vector to store the vegetables. Derive
the Debug trait.

We need to implement the following 4 functions/methods on
a Salad. All 4 must have a complementary unit test. It's up
to you whether you want to write your tests first (TDD) or
write your implementation first. Follow the best practices
for unit tests (modules, configuration, etc). Feel free
to utilize any helper crates (pretty_assertions, rstest,
etc).

First, define a 'new' constructor function that accepts a
'protein', a 'vegetables' vector, and a 'dressing' and
returns an instance of the Salad. In the test, assert that
the 3 fields of the Salad are correctly populated.

Next, define an 'is_valid' method that returns a Boolean.
Return a true if a salad has more than 0 vegetables.

Next, define a 'calories' method that calculates the total
calories in the salad. The Vegetable, Protein, and Dressing
enums all support a 'calories' method that return the
calories of the item. Remember that 'vegetables' is a vector
of multiple Vegetable values -- you'll have to include all of
them in your calculation.

Finally, define a 'has_duplicate_vegetables' method. It
should determine if the salad includes any vegetable more
than once. Return a Boolean.
*/

use std::collections::{HashMap, HashSet};

trait Caloric {
    fn calories(&self) -> u32;
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Vegetable {
    Tomato,
    Cucumber,
    SweetPotato,
}

impl Caloric for Vegetable {
    fn calories(&self) -> u32 {
        match self {
            Self::Tomato => 20,
            Self::Cucumber => 15,
            Self::SweetPotato => 100,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Protein {
    CrispyChicken,
    FriedChicken,
    Steak,
    Tofu,
}

impl Caloric for Protein {
    fn calories(&self) -> u32 {
        match self {
            Self::CrispyChicken => 400,
            Self::FriedChicken => 500,
            Self::Steak => 300,
            Self::Tofu => 200,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Dressing {
    Ranch,
    Vinaigrette,
    Italian,
}

impl Caloric for Dressing {
    fn calories(&self) -> u32 {
        match self {
            Self::Ranch => 150,
            Self::Vinaigrette => 120,
            Self::Italian => 130,
        }
    }
}

#[derive(Debug)]
struct Salad {
    protein: Protein,
    vegetables: Vec<Vegetable>,
    dressing: Dressing,
}

impl Salad {
    fn new(protein: Protein, vegetables: Vec<Vegetable>, dressing: Dressing) -> Self {
        Self {
            protein,
            vegetables,
            dressing,
        }
    }

    fn is_valid(&self) -> bool {
        self.vegetables.len() > 0
    }

    fn calories(&self) -> u32 {
        let protein_calories = self.protein.calories();
        let dressing_calories = self.dressing.calories();
        let vegetable_calories = self.vegetables.iter().fold(0, |accumulator, vegetable| {
            accumulator + vegetable.calories()
        });
        protein_calories + dressing_calories + vegetable_calories
    }

    fn has_duplicate_vegetables(&mut self) -> bool {
        let mut salad_vegetables: HashSet<Vegetable> = HashSet::new();

        for vegetable in self.vegetables.iter() {
            if salad_vegetables.contains(vegetable) {
                return true;
            } else {
                salad_vegetables.insert(vegetable.clone());
            };
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::{fixture, rstest};

    #[fixture]
    fn salad_with_three_vegetables() -> Salad {
        let protein = Protein::CrispyChicken;
        let dressing = Dressing::Italian;

        let salad = Salad {
            protein,
            dressing,
            vegetables: vec![
                Vegetable::Tomato,
                Vegetable::Cucumber,
                Vegetable::SweetPotato,
            ],
        };
        salad
    }

    #[rstest]
    fn correctly_populates_salad_fields(salad_with_three_vegetables: Salad) {
        assert_eq!(salad_with_three_vegetables.protein, Protein::CrispyChicken);
        assert_eq!(salad_with_three_vegetables.dressing, Dressing::Italian);
        assert_eq!(salad_with_three_vegetables.vegetables.len(), 3);
        assert_eq!(salad_with_three_vegetables.vegetables[0], Vegetable::Tomato);
        assert_eq!(
            salad_with_three_vegetables.vegetables[1],
            Vegetable::Cucumber
        );
        assert_eq!(
            salad_with_three_vegetables.vegetables[2],
            Vegetable::SweetPotato
        );
    }

    #[test]
    fn returns_true_when_salad_has_one_or_more_vegetables() {
        let salad = Salad {
            protein: Protein::CrispyChicken,
            vegetables: vec![
                Vegetable::Tomato,
                Vegetable::Cucumber,
                Vegetable::SweetPotato,
            ],
            dressing: Dressing::Italian,
        };

        assert_eq!(salad.is_valid(), true);
        assert_ne!(salad.is_valid(), false);
    }
}
