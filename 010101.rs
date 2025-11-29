use std::io;

fn main() {
    let mut user_balance: f64 = 1500.0;

    loop {
        println!("==============================");
        println!("           MAIN MENU          ");
        println!("==============================");
        println!("1. Withdraw money");
        println!("2. Deposit money");
        println!("3. Check balance");
        println!("4. Exit");
        println!("Choose an option:");

        let mut user_option = String::new();
        io::stdin()
            .read_line(&mut user_option)
            .expect("Failed to read input...");

        let user_option_number: i32 = match user_option.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("You must enter a valid number.");
                continue;
            }
        };

        match user_option_number {
            1 => {
                println!("Enter the amount to withdraw:");

                let mut withdraw_input = String::new();
                io::stdin()
                    .read_line(&mut withdraw_input)
                    .expect("Failed to read input...");

                let withdraw_amount: f64 = match withdraw_input.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!("You must enter a valid number.");
                        continue;
                    }
                };

                if withdraw_amount > user_balance {
                    println!("Amount exceeds your current balance.");
                } else {
                    user_balance -= withdraw_amount;
                    println!("Withdrawal successful.");
                    println!("Current balance: {}", user_balance);
                }
            }
            2 => {
                println!("Enter the amount to deposit:");

                let mut deposit_input = String::new();
                io::stdin()
                    .read_line(&mut deposit_input)
                    .expect("Failed to read input...");

                let deposit_amount: f64 = match deposit_input.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!("You must enter a valid number.");
                        continue;
                    }
                };

                if deposit_amount <= 0.0 {
                    println!("You cannot deposit negative or zero amounts.");
                } else {
                    user_balance += deposit_amount;
                    println!("Deposit successful.");
                    println!("Current balance: {}", user_balance);
                }
            }

            3 => {
                println!("Checking balance...");
                println!("Current balance: {}", user_balance);
            }
            4 => {
                println!("Exiting program...");
                break;
            }

            _ => println!("Unknown option. Try again."),
        }
    }
}
