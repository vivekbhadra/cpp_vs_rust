use std::io;

fn main() {
    let values = [10, 20, 30];
    let mut input = String::new();

    println!("Enter an index (0-2):");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let index: usize = input.trim().parse().expect("Please enter a valid number");

    match values.get(index) {
        Some(value) => println!("Value: {value}"),
        None => println!("Index {index} is out of bounds"),
    }
}
