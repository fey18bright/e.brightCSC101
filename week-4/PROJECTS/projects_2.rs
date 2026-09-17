// Rust program to determine annual incentive based on experience and age

use std::io;

fn main() {
    let mut input_exp = String::new();
    let mut input_age = String::new();

    println!("Is the employee experienced? (yes/no): ");
    io::stdin().read_line(&mut input_exp).expect("Failed to read input");
    let experience = input_exp.trim().to_lowercase();

    if experience == "yes" || experience == "experienced" {
        println!("Enter the employee's age: ");
        io::stdin().read_line(&mut input_age).expect("Failed to read input");
        let age: i32 = input_age.trim().parse().expect("Not a valid number");

        if age >= 40 {
            println!("Annual Incentive: N1,560,000");
        } else if age >= 30 && age <= 39 {
            println!("Annual Incentive: N1,480,000");
        } else {
            // Covers below 28 and any gap (like 28-29) if not explicitly categorized
            println!("Annual Incentive: N1,300,000");
        }
    } else {
        println!("Annual Incentive: N100,000");
    }
}