struct Laptop {
    brand: String,
    quantity: u32,
    price: u32,
}


impl Laptop {
    fn cost(&self) -> u32 {
        self.quantity * self.price
    }
}


fn main() {
    let hp = Laptop {
        brand: "HP".to_string(),
        quantity: 3,
        price: 650000,
    };


    let ibm = Laptop {
        brand: "IBM".to_string(),
        quantity: 3,
        price: 755000,
    };


    let toshiba = Laptop {
        brand: "Toshiba".to_string(),
        quantity: 3,
        price: 550000,
    };


    let dell = Laptop {
        brand: "Dell".to_string(),
        quantity: 3,
        price: 850000,
    };


    let total_cost =
        hp.cost() + ibm.cost() + toshiba.cost() + dell.cost();


    println!("Cost of 3 {} laptops = {}", hp.brand, hp.cost());
    println!("Cost of 3 {} laptops = {}", ibm.brand, ibm.cost());
    println!("Cost of 3 {} laptops = {}", toshiba.brand, toshiba.cost());
    println!("Cost of 3 {} laptops = {}", dell.brand, dell.cost());


    println!("Total cost = {}", total_cost);
}