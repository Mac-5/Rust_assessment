use std::io::stdin;

fn main() {
    println!("=== BUDGET TRACKER CLI ===");

    let mut budget = read_number("Enter starting budget:");

    let mut expenses: Vec<u16> = Vec::new();

    // Loop until budget is used up
    while budget > 0 {
        println!("\nCurrent balance: {}", budget);

        let expense = read_number("Enter expense amount (0 to stop):");

        if expense == 0 {
            break;
        }

        if expense > budget {
            println!("⚠️ Expense exceeds remaining budget!");
            continue;
        }

        budget -= expense;
        expenses.push(expense);

        if budget <= 10 {
            println!("⚠️ Warning: Budget is low!");
        }
    }

    print_summary(&expenses, budget);
}

fn read_number(prompt: &str) -> u16 {
    println!("{}", prompt);

    let mut input = String::new();
    stdin().read_line(&mut input).expect("Failed to read");

    input.trim().parse().unwrap_or(0)
}

fn print_summary(expenses: &Vec<u16>, remaining: u16) {
    println!("\n=== SUMMARY ===");

    let total_spent: u16 = expenses.iter().sum();

    println!("Total spent: {}", total_spent);
    println!("Remaining budget: {}", remaining);
    println!("Number of expenses: {}", expenses.len());

    println!("All expenses:");
    for (i, e) in expenses.iter().enumerate() {
        println!("{}: {}", i + 1, e);
    }
}

