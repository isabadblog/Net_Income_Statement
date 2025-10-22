use std::io::{self, Write};

//Define a struct to hold t he income statement data.
struct IncomeStatement {
    revenue: f64,
    cost_of_goods_sold: f64,
    operating_expenses: f64,
    interest_expense: f64,
    tax_expense: f64,
}

//Function to get a numerical input from the user
fn get_input(prompt: &str) -> f64 {
    loop {
        //print the prompt to the console.
        eprint!(":{} ", prompt);
        io::stdout().flush().expect("Failed to flush stdout");

        //Read a line of input from the user
        let mut input = String::new();
        io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

        //Trim whitespace and parse the input into a floating-point number.
        match input.trim().parse::<f64>() {
            Ok(num) => return num, //if successful return the number
            Err(_) => {
                //if parsing fails, inform the user and loop again.
                println!("Invalid input. Please enter a valid number.");
                continue;
            }
        }
    }
}

//function to calculate and print the income statement.
fn calculate_and_print_statement(statement: IncomeStatement) {
    //perform the calculations.
    let gross_profit = statement.revenue - statement.cost_of_goods_sold;
    let operating_income = gross_profit - statement.operating_expenses;
    let earnings_before_tax = operating_income - statement.interest_expense;
    let net_income = earnings_before_tax - statement.tax_expense;

    //Print hte formatted income statement.
    println!("\n---- Income Statement ---");
    println!("{: <30} {:>15.2}", "Revenue",statement.revenue);
    println!("{: <30} {:>15.2}","Cost of Goods Sold",statement.cost_of_goods_sold);
    println!("---------------------------------------------------------------------------");
    println!("{: <30} {:>15.2}", "Gross Profit",gross_profit);
    println!("                                                                           ");
    println!("                                                                           ");
    println!("{: <30} {:>15.2}", "Operating Expenses", statement.operating_expenses);
    println!("{: <30} {:>15.2}", "Operating Income", operating_income);
    println!("{: <30} {:>15.2}", "Interest Expense", statement.interest_expense);
    println!("----------------------------------------------------------------------------");
    println!("{: <30} {:>15.2}", "Earnings Before Tax", earnings_before_tax);
    println!("                                                                            ");
    println!("                                                                            ");
    println!("{: <30} {:>15.2}", "Tax Expense", statement.tax_expense);
    println!("---------------------------------------------------------------------------");
    println!("{: <30} {:>15.2}", "Net Income", net_income);
    println!("");
}
fn main() {
    eprintln!("Welcome to the Rust Net Income Statement Builder!");
    eprintln!("please enter the financial amounts requested below.");

    //Gather all the necessary inputs from the user.
    let revenue = get_input("Enter total Revenue: ");
    let cost_of_goods_sold = get_input("Enter the Cost of Goods Sold: ");
    let operating_expenses = get_input("Enter the Operating Expenses: ");
    let interest_expense = get_input("Enter the Interest Expense: ");
    let tax_expense = get_input("Enter the Tax Expense: ");

    //Create a  new Income Statement struct with the user's input.
    let statement = IncomeStatement {
        revenue,
        cost_of_goods_sold,
        operating_expenses,
        interest_expense,
        tax_expense,
    };

    //Call the function to calculate and print the final statement.
    calculate_and_print_statement(statement);
}
