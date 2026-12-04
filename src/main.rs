use colored::Colorize;
use rand::seq::IndexedRandom;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const ANDY_ASCII: &str = "==========*********#####################%##%#
===--===+******++++++****###################%
----===+++=+++*=*=.:--:===-=+################
---===++==:=-=-=+-==+=====+=-=*##############
--==+==-::-::::=+**=====++==+==*#############
====-:::::::::==*#*==--=--=====***###########
===-::::::::--=+*#*+=-==-:-==-==+*###########
==+=-.:.:-===**####***#*+=+*+---=+*##########
=+++:.:-=-======++**###***#%#+--==*##########
+++=.:-==---=======***++++**#*=:=***#########
+++::.:=====+++==+:+%*:*=*%###+=+*###########
+++:=-*===-::-==**:=+=%---=***#**:*#*########
+++-:=++***#%%%%*:*%%%*%%*=*%%%*****##*######
==-:-==*+*#*****-*==**%+%%%%%%##=****###*####
:::-======++**+==::==.-****++**#***********##
:::=-=======+++===+++********###***#****#*#*#
:--===============**%%%#*+****#************##
--==-========---::-:---*+==+**#**************
=+**+-=======--:::::::..:=++**#**************
===+++-==============***+=+******************
===+++==============+*##**+******************
==+++++---=====++**#####*********************
@@+++++---=--==+***####**+*******************
@%+++++-=---=-======+++++********************
*+++++---===---========+*********************
::::=================+***********************";

fn is_number(s: &str) -> bool {
    s.trim().parse::<f64>().is_ok()
}

fn yams(flags: Vec<String>) {
    let pink = flags.iter().any(|f| f == "--pink") || flags.iter().any(|f| f == "-p");
    let used_both_pink_flags =
        flags.iter().any(|f| f == "--pink") && flags.iter().any(|f| f == "-p");

    if pink {
        println!(
            "{} pink yams requested! goons may be immaculate",
            "warning:".yellow().bold()
        );
    }
    if used_both_pink_flags {
        println!(
            "{} -p and --pink are aliases; using both is unnecessary",
            "warning:".yellow().bold()
        );
    }

    println!("{} how many? ", "?".yellow().bold());

    io::stdout().flush().unwrap();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).unwrap() == 0 {
        return; // EOF (Ctrl+D)
    }
    let input = input.trim();
    thread::sleep(Duration::from_millis(500));
    if !is_number(&input) {
        println!("{} that's not a number", "error:".red().bold())
    } else {
        if input.contains('.') {
            println!("{} bro u cant HaV HaF a yam.", "error:".red().bold())
        } else {
            let num: i64 = input.parse().unwrap();
            if num < 1 {
                println!("{} bad kitten", "error:".red().bold())
            } else if pink {
                println!(
                    "{}",
                    format!("ORDERED {} PINK YAMS. CONSUME IN MODERATION!!1", num)
                        .white()
                        .on_truecolor(255, 0, 255)
                );
            } else {
                println!(
                    "{} {} poor like kenny",
                    "error:".red().bold(),
                    "insufficient account balance:".bold()
                );
            }
        }
    }
}

fn main() {
    //const VERSION: &str = env!("CARGO_PKG_VERSION");
    let mut gassiness = 0;

    // all gc members btw :joy:
    let fems = [
        "keylen",
        "bmc",
        "lilac",
        "foks",
        "i_haf",
        "joe",
        "laziestdonut",
        "plasma airjet",
        "val",
        "avara",
        "washy",
        "shade",
        "coolguy",
        "ambush",
    ];

    println!("Plasmixiryum Integrated Shell System 6: My name is avara and i'm rlly into farts. *BRAAAAAAP*");
    println!("Type 'help' for guidance from the all-new Plasma AI Assistant!");
    loop {
        print!("> ");

        // Flush stdout so the prompt appears before waiting for input
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break; // EOF (Ctrl+D)
        }

        if input.starts_with("cargo ") {
            println!("dumbass");
            continue;
        }

        // First word is the command, the rest are flags (e.g. "yams --pink")
        let line = input.trim().to_lowercase();
        let mut parts = line.split_whitespace();
        let cmd = parts.next().unwrap_or("");
        let flags: Vec<String> = parts.map(String::from).collect();

        let line_no_whitespace = line.replace(' ', "");
        if line_no_whitespace == "fem|yams" {
            let pick = fems.choose(&mut rand::rng()).unwrap();
            println!("attempting to acquire yams from {}...", pick.bold());
        } else {
            match cmd {
                "yams" => yams(flags),
                "verity" => {
                    println!("{} Hello, I'm Verity, your personal helper friend! Ask me anything! I know everything.", "?".yellow().bold());

                    io::stdout().flush().unwrap();

                    let mut input = String::new();
                    if io::stdin().read_line(&mut input).unwrap() == 0 {
                        return; // EOF (Ctrl+D)
                    }
                    // let input = input.trim();

                    println!("{}", "Processing...".yellow());
                    
                    thread::sleep(Duration::from_millis(500));

                    println!("{}", "That question fucking sucked. *turns evil* *kills*".black().on_red().bold());
                },
                "killeveryone" => println!("fuckkkk everyone is dead fuckkk its so over"),
                "fem" => {
                    let pick = fems.choose(&mut rand::rng()).unwrap();
                    println!("{}", pick);
                },
                "andy" => println!("{}", ANDY_ASCII),
                "fortune" => {
                    let harm_in_days = rand::random_range(4..=122);
                    println!("Harm in {} days\nDeath in {} days", harm_in_days, harm_in_days + rand::random_range(1..=3));
                },
                "getgassier" => {
                    gassiness+=10;
                    println!("{} you are now at {}% gassiness.", "gassy:".green().bold(), gassiness)
                },
                "fart" => {
                    if gassiness < 1 {
                        println!("{} you need to be holding gas in before opening yo bootyhole.", "OOPSIE POOPSIE!".red().bold());
                    } else {
                        println!("{} you just farted {}% atmosphere's worth of gas!", "BRAAAAP!".bold().green(), gassiness);
                        gassiness = 0;
                    }
                }
                "help" | "?" => println!(
                    "{}
{}

- {} order yams online
    {}
    -p, --pink           Orders pink yams

    {} pipe fem into yams with 'fem | yams' to get the yams of a random fem
- {} kill everyone
- {} generate a random fem
- {} view a photo of an evil boy with a brittle, black heart.
    {} you might want to enlarge your terminal for this one
- {} tell your fortune
- {} become incredibly gassy
- {} let all ur stinky gas out. u must have ran getgassier at least once before T.S.
- {} view this menu (alias: ?)
- {} quit the terminal session (aliases: quit, q)",
                    "commands".underline().bold(),
                    "THIS IS NOT A FETISH APP EVERYTHING HERE IS A JOKE".bold().black().on_white(),
                    "yams:".bold(),
                    "options".bold(),
                    "tip:".italic(),
                    "killeveryone:".bold(),
                    "fem:".bold(),
                    "andy:".bold(),
                    "tip:".italic(),
                    "fortune:".bold(),
                    "getgassier:".bold(),
                    "fart:".bold(),
                    "help:".bold(),
                    "exit:".bold()
                ),
                "quit" | "exit" | "q" => {
                    println!("exited session");
                    break;
                }
                "" => println!("{} please enter a command", "error:".red().bold()),
                _ => println!("{} invalid command", "error:".red().bold()),
            }
        }
    }
}
