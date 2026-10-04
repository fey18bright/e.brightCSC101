use std::io;

fn main() {
    println!("======== RESTAURANT MENU ========");
    println!("P -> Poundo Yam / Edinkaiko Soup : N3,200");
    println!("F -> Fried Rice & Chicken        : N3,000");
    println!("A -> Amala & Ewedu Soup          : N2,500");
    println!("E -> Eba & Egusi Soup            : N2,000");
    println!("W -> White Rice & Stew           : N2,500");
    println!("=================================");

    // Read food code selection
    println!("\nEnter the code for your order (P, F, A, E, W):");
    let mut code_input = String::new();
    io::stdin()
        .read_line(&mut code_input)
        .expect("Failed to read line");

    let code = code_input.trim().to_uppercase();

    // Determine unit price based on user selection
    let unit_price: f64 = if code == "P" {
        3200.0
    } else if code == "F" {
        3000.0
    } else if code == "A" {
        2500.0
    } else if code == "E" {
        2000.0
    } else if code == "W" {
        2500.0
    } else {
        println!("Invalid food selection code!");
        return;
    };

    // Read quantity
    println!("Enter the quantity:");
    let mut qty_input = String::new();
    io::stdin()
        .read_line(&mut qty_input)
        .expect("Failed to read line");

    let quantity: f64 = match qty_input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid quantity entered!");
            return;
        }
    };

    // Calculate subtotal
    let total_charge = unit_price * quantity;
    println!("\nSubtotal: N{:.2}", total_charge);

    // Apply 5% discount if total charge is greater than N10,000
    if total_charge > 10000.0 {
        let discount = total_charge * 0.05;
        let final_total = total_charge - discount;
        println!("Congratulations! You got a 5% discount of N{:.2}", discount);
        println!("Final Total: N{:.2}", final_total);
    } else {
        println!("Final Total: N{:.2}", total_charge);
    }
}