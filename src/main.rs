use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Debug, Clone)]
struct Bill {
    id: u32,
    name: String,
    amount: f64,
}

fn main() {
    let mut bills: HashMap<u32, Bill> = HashMap::new();
    let mut next_id = 1;

    loop {
        println!("\n=== Bill Manager ===");
        println!("1. Add bill");
        println!("2. View bills");
        println!("3. Remove bill");
        println!("4. Edit bill");  // New option
        println!("5. Quit");       // Moved to 5
        print!("Enter choice: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => add_bill(&mut bills, &mut next_id),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills), // New function call
            "5" => {
                println!("Bye!");
                break;
            }
            _ => println!("Invalid choice"),
        }
    }
}

fn add_bill(bills: &mut HashMap<u32, Bill>, next_id: &mut u32) {
    print!("Enter bill name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin().read_line(&mut name).unwrap();

    print!("Enter amount: ");
    io::stdout().flush().unwrap();
    let mut amount_str = String::new();
    io::stdin().read_line(&mut amount_str).unwrap();

    let amount: f64 = match amount_str.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid amount! Must be a number.");
            return;
        }
    };

    bills.insert(*next_id, Bill { 
        id: *next_id, 
        name: name.trim().to_string(), 
        amount 
    });
    println!("Added bill with ID: {}", *next_id);
    *next_id += 1;
}

fn view_bills(bills: &HashMap<u32, Bill>) {
    if bills.is_empty() {
        println!("No bills yet.");
        return;
    }
    println!("\n--- Your Bills ---");
    for bill in bills.values() {
        println!("ID: {} | {} | ${:.2}", bill.id, bill.name, bill.amount);
    }
}

fn remove_bill(bills: &mut HashMap<u32, Bill>) {
    print!("Enter ID to remove: ");
    io::stdout().flush().unwrap();
    let mut id_str = String::new();
    io::stdin().read_line(&mut id_str).unwrap();

    let id: u32 = match id_str.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid ID!");
            return;
        }
    };

    if bills.remove(&id).is_some() {
        println!("Bill removed!");
    } else {
        println!("Bill with ID {} not found.", id);
    }
}

// New function
fn edit_bill(bills: &mut HashMap<u32, Bill>) {
    print!("Enter ID to edit: ");
    io::stdout().flush().unwrap();
    let mut id_str = String::new();
    io::stdin().read_line(&mut id_str).unwrap();

    let id: u32 = match id_str.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid ID!");
            return;
        }
    };

    match bills.get_mut(&id) {
        Some(bill) => {
            print!("Enter new name [{}]: ", bill.name);
            io::stdout().flush().unwrap();
            let mut new_name = String::new();
            io::stdin().read_line(&mut new_name).unwrap();
            let new_name = new_name.trim();
            if !new_name.is_empty() {
                bill.name = new_name.to_string();
            }

            print!("Enter new amount [${:.2}]: ", bill.amount);
            io::stdout().flush().unwrap();
            let mut new_amount_str = String::new();
            io::stdin().read_line(&mut new_amount_str).unwrap();
            let new_amount_str = new_amount_str.trim();
            if !new_amount_str.is_empty() {
                match new_amount_str.parse::<f64>() {
                    Ok(n) => bill.amount = n,
                    Err(_) => println!("Invalid amount, keeping old one."),
                }
            }
            println!("Bill updated!");
        }
        None => println!("Bill with ID {} not found.", id),
    }
}