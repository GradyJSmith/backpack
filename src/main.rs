use serde::{Deserialize, Serialize};
use serde_json::from_str;
use std::io;
use std::process;

#[derive(Deserialize, Serialize, Debug)]
struct Program {
    #[serde(rename = "userId")]
    user_id: usize,
    id: usize,
    title: String,
    size: u64,
    location: String,
    installed: bool,
}
fn welcome() {
    println!("Welcome to backpack CLI. Type help for help");
}

fn help() {
    println!(
        "Commands:\nExit: Quits backpack\nPrintManifest: Prints app manifest\nInstall program: Installs specified program\nUninstall program: Removes specified program\nCheck programname: Checks if a certain program with that title is available."
    );
}
fn print_manifest() {
    let json = std::fs::read_to_string("Manifest.json").unwrap();
    let manifest = from_str::<Vec<Program>>(&json);
    println!("{:#?}", manifest);
}
fn exit() {
    println!("Quitting Backapck...");
    process::exit(0);
}
fn check(name: &str) {
    let json = std::fs::read_to_string("Manifest.json").unwrap();
    let manifest = from_str::<Vec<Program>>(&json).unwrap();

    // Find the first program whose title matches `name` (ignoring uppercase/lowercase)
    if let Some(program) = manifest.iter().find(|p| p.title.eq_ignore_ascii_case(name)) {
        if program.installed {
            println!(
                "Found! ID: {} | Size in bytes: {} | Program is already installed at {}",
                program.id, program.size, program.location
            );
        } else {
            println!(
                "Found! ID: {} | Size in bytes: {} | To install, run: install {}",
                program.id, program.size, program.title
            );
        }
    } else {
        println!("No program found with the title '{}'.", name);
    }
}

fn main() {
    welcome();
    let mut running = true;
    while running {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Improper Input: Please try again.");
        let cmd = input.trim().to_lowercase();
        if cmd == "exit" {
            running = false;
        } else if cmd == "help" {
            help();
        } else if cmd == "printmanifest" {
            print_manifest();
        } else if let Some(name) = cmd.strip_prefix("check ") {
            check(name.trim());
        } else {
            println!("Invalid Command: Please try again.")
        }
    }
    exit();
}
