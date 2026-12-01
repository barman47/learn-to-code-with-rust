/*
Define a `color_to_number` function that accepts a 'color'
parameter (a string). Use if, else if, and else
statements to return a corresponding numeric value based
on the following rules:
1. If the color is "red", return 1.
2. If the color is "green", return 2.
3. If the color is "blue", return 3.
4. If the color is any other string, return 0.

Refactor the function above to use the `match` statement
instead of if, else if, and else.

Define a `factorial` function that calculates the
factorial of a number. The factorial is the product
of multiplying a number by every incremental
number leading up to it, starting from 1.

Examples:
The factorial of 5 is 5 * 4 * 3 * 2 * 1 = 120
factorial(5) should return 120.

The factorial of 4 is 4 * 3 * 2 * 1 = 24
factorial(4) should return 24.

Implement two solutions/functions for the problem.
The first solution should not use recursion.
The second solution should use recursion.
*/

fn color_to_number(color: &str) -> i32 {
    let number = match color {
        "red" => 1,
        "green" => 2,
        "blue" => 3,
        _ => 0,
    };
    return number;
}

fn factorial_recursive(number: i32) -> i32 {
    if number == 1 {
        return 1;
    }
    return number * factorial_recursive(number - 1);
}

fn factorial_iterative(number: i32) -> i32 {
    let mut current_number = number;
    let mut result = 1;

    loop {
        result = result * current_number;
        current_number = current_number - 1;
        println!("result: {result}");

        if current_number == 1 {
            break;
        }
    }
    return result;
}

fn main() {
    let factorial_result = factorial_iterative(5);
    println!("factorial of 5 is {factorial_result}");

    let factorial_recursive = factorial_recursive(5);
    println!("factorial of 5 is {factorial_recursive}");
}
