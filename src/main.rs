use std::io;

fn main() {
    // Main title — appears only once
    println!("================================");
    println!("       🔐 WHO HACKED ME?");
    println!("================================");
    println!();
    println!("     CYBERSECURITY INVESTIGATION");
    println!();

    // Main menu loop
    loop {
        println!("[1] Start Investigation");
        println!("[2] How to Play");
        println!("[3] Exit");
        println!();
        println!("Enter your choice:");

        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .unwrap();

        match choice.trim() {
            "1" => {
                start_investigation();
            }

            "2" => {
                println!();
                println!("================================");
                println!("        📖 HOW TO PLAY");
                println!("================================");
                println!();
                println!("1. Investigate the evidence.");
                println!("2. Examine the suspects.");
                println!("3. Find clues.");
                println!("4. Identify the hacker.");
                println!();
                println!("Returning to main menu...");
                println!();
            }

            "3" => {
                println!();
                println!("👋 Thanks for playing!");
                break;
            }

            _ => {
                println!();
                println!("❌ Invalid choice.");
                println!("Please enter 1, 2, or 3.");
                println!();
            }
        }
    }
}

fn start_investigation() {
    println!();
    println!("================================");
    println!("          CASE #001");
    println!("      THE MIDNIGHT BREACH");
    println!("================================");
    println!();

    println!("🚨 INCIDENT REPORT");
    println!();
    println!("At 03:14 AM, an unauthorized login");
    println!("was detected inside the company network.");
    println!();
    println!("A confidential database was accessed.");
    println!("The attacker disappeared before security");
    println!("could identify them.");
    println!();

    println!("There are five suspects:");
    println!();
    println!("[1] Ameena");
    println!("[2] Asjal");
    println!("[3] Ahmed");
    println!("[4] Mahad");
    println!("[5] Abdullah");

    investigation_menu();
}

fn investigation_menu() {
    loop {
        println!();
        println!("================================");
        println!("       INVESTIGATION MENU");
        println!("================================");
        println!();

        println!("[1] Examine Ameena");
        println!("[2] Examine Asjal");
        println!("[3] Examine Ahmed");
        println!("[4] Examine Mahad");
        println!("[5] Examine Abdullah");
        println!("[6] View login records");
        println!("[7] Make an accusation");
        println!("[8] Leave investigation");
        println!();

        println!("Enter your choice:");

        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .unwrap();

        match choice.trim() {
            "1" => {
                println!();
                println!("👤 AMEENA");
                println!("Role: Security Administrator");
                println!("Status: Working remotely");
                println!();
                println!("🔎 CLUE:");
                println!("Ameena had permission to access the database.");
                println!("However, her computer was offline at 03:14 AM.");
            }

            "2" => {
                println!();
                println!("👤 ASJAL");
                println!("Role: Mechanical Engineer");
                println!("Status: Working in the office");
                println!();
                println!("🔎 CLUE:");
                println!("Asjal had access to the network systems.");
                println!("A security camera shows Asjal near");
                println!("the server room at 03:10 AM.");
            }

            "3" => {
                println!();
                println!("👤 AHMED");
                println!("Role: Software Developer");
                println!("Status: On vacation");
                println!();
                println!("🔎 CLUE:");
                println!("Ahmed was not in the office.");
                println!("However, his developer account was used");
                println!("at 03:14 AM.");
            }

            "4" => {
                println!();
                println!("👤 MAHAD");
                println!("Role: Database Analyst");
                println!("Status: Working from home");
                println!();
                println!("🔎 CLUE:");
                println!("Mahad noticed several failed login attempts.");
                println!("He reported the activity at 03:20 AM.");
            }

            "5" => {
                println!();
                println!("👤 ABDULLAH");
                println!("Role: System Administrator");
                println!("Status: Working in the office");
                println!();
                println!("🔎 CLUE:");
                println!("Abdullah had administrator privileges.");
                println!("His access card was used to enter");
                println!("the server room at 03:05 AM.");
            }

            "6" => {
                println!();
                println!("💻 LOGIN RECORDS");
                println!();
                println!("03:12 AM - Failed login attempt");
                println!("03:13 AM - Failed login attempt");
                println!("03:14 AM - Successful login");
                println!("03:16 AM - Database accessed");
                println!("03:18 AM - Suspicious file downloaded");
            }

            "7" => {
                println!();
                println!("================================");
                println!("        ⚠️ FINAL ACCUSATION");
                println!("================================");
                println!();

                println!("Who do you believe hacked the system?");
                println!();
                println!("[1] Ameena");
                println!("[2] Asjal");
                println!("[3] Ahmed");
                println!("[4] Mahad");
                println!("[5] Abdullah");
                println!();

                let mut accusation = String::new();

                io::stdin()
                    .read_line(&mut accusation)
                    .unwrap();

                match accusation.trim() {
                    "1" => {
                        println!();
                        println!("❌ WRONG ACCUSATION!");
                        println!("Ameena's computer was offline at 03:14 AM.");
                    }

                    "2" => {
                        println!();
                        println!("❌ WRONG ACCUSATION!");
                        println!("There is no evidence connecting");
                        println!("Asjal to the unauthorized login.");
                    }

                    "3" => {
                        println!();
                        println!("🎉 CASE SOLVED!");
                        println!();
                        println!("The hacker was AHMED!");
                        println!();
                        println!("His account was used at 03:14 AM");
                        println!("while he was supposedly on vacation.");
                        println!();
                        println!("🔐 The attacker used Ahmed's credentials");
                        println!("to access the confidential database.");
                        println!();
                        println!("🏆 Excellent investigation!");
                        println!();
                        println!("Returning to main menu...");

                        break;
                    }

                    "4" => {
                        println!();
                        println!("❌ WRONG ACCUSATION!");
                        println!("Mahad reported the suspicious activity.");
                    }

                    "5" => {
                        println!();
                        println!("❌ WRONG ACCUSATION!");
                        println!("The evidence does not connect Abdullah");
                        println!("to the 03:14 AM attack.");
                    }

                    _ => {
                        println!();
                        println!("❌ Invalid accusation.");
                    }
                }
            }

            "8" => {
                println!();
                println!("Leaving investigation...");
                println!("Returning to main menu...");
                break;
            }

            _ => {
                println!();
                println!("❌ Invalid choice.");
            }
        }
    }
}