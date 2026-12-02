use colored::Colorize;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use rand::seq::IndexedRandom;

fn is_number(s: &str) -> bool {
    s.trim().parse::<f64>().is_ok()
}

fn main() {
    //const VERSION: &str = env!("CARGO_PKG_VERSION");

    // all gc members btw :joy:
    let fems = ["keylen", "bmc", "lilac", "foks", "i_haf", "joe", "laziestdonut", "plasma airjet", "val", "avara"];

    println!("Plasmixiryum Integrated Shell System 3.1: Oh my god, they killed I_HaF! You bastards!");
    loop {
        print!("> ");

        // Flush stdout so the prompt appears before waiting for input
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break; // EOF (Ctrl+D)
        }

        match input.trim().to_lowercase().as_str() {
            "yams" => {
                println!("{} how many? ", "?".yellow().bold());

                io::stdout().flush().unwrap();

                let mut input = String::new();
                if io::stdin().read_line(&mut input).unwrap() == 0 {
                    break; // EOF (Ctrl+D)
                }
                let input = input.trim();
                thread::sleep(Duration::from_millis(500));
                if !is_number(&input) {
                    println!("{} that's not a number", "error:".red().bold())
                } else {
                    if input.contains('.') {
                        println!("{} bro u cant HaV HaF a yam.", "error:".red().bold())
                    } else {
                        let num: i32 = input.parse().unwrap();
                        if num < 1 {
                            println!("{} bad kitten", "error:".red().bold())
                        } else {
                            println!("{} {} poor like kenny", "error:".red().bold(), "insufficient account balance:".bold());
                        }
                    }
                }
            },
            "killeveryone" => println!("fuckkkk everyone is dead fuckkk its so over"),
            "fem" => {
                let pick = fems.choose(&mut rand::rng()).unwrap();
                println!("{}", pick);
            },
            "fem | yams" | "fem |yams" | "fem| yams" => {
                let pick = fems.choose(&mut rand::rng()).unwrap();
                println!("attempting to acquire yams from {}...", pick.bold());
            },
            "help" | "?" => println!("{}

- {} order yams online
- {} kill everyone
- {} generate a random fem
- {} view this menu (alias: ?)
- {} quit the terminal session (aliases: quit, q)",
"commands".underline().bold(), "yams:".bold(), "killeveryone:".bold(), "fem:".bold(), "help:".bold(), "exit:".bold()
),
            "quit" | "exit" | "q" => {
                println!("exited session");
                break;
            },
            "" => println!("{} please enter a command", "error:".red().bold()),
            _ => println!("{} invalid command", "error:".red().bold()),
        }
    }
}
