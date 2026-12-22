use std::{env, process};

use tip::TipCli;

fn usage() {
    eprintln!("Usage: tip <project> <command> <function>");
    eprintln!("    -- project:");
    eprintln!("          <project>        The name of the project");
    eprintln!("    -- commands:");
    eprintln!("           create          to create project|tip");
    eprintln!("           update          to update project|tip");
    eprintln!("           delete          to delete project|tip"); // not implemented
    eprintln!("           show            to show   project|tip");
    eprintln!("    -- functions:");
    eprintln!("           @tip            create new tip");
    eprintln!("           @project        create new project");
    eprintln!("           @where          specify a condition");
    eprintln!("           @all            show all not-done tips");
    eprintln!("Not implemented: use `help command|function <name>` to learn more about them."); // not implemented
}

fn main() {
    let debug = false;
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 || args.len() < 4 {
        eprintln!("Error: Not enough arguments provided");
        usage();
        process::exit(1);
    } else if args[1].contains(&"help".to_string()) {
        usage();
        process::exit(0);
    }
    if debug {
        println!("Args:");
        println!("    project: {}", args[1]);
        println!("    command: {}", args[2]);
        println!("    function: name {}", args[3]);
        println!("              args {:?}", args[4..].to_vec());
    }
    let tip_cli = TipCli::init(&args).unwrap_or_else(|e| {
        eprintln!("Error: TipCli::init failed: {e}");
        process::exit(1);
    });
    if debug {
        println!("{:?}\n", tip_cli);
    }
    let cursor = tip_cli.perform().unwrap_or_else(|e| {
        eprintln!("Error: TipCli::perform failed: {e}");
        usage();
        process::exit(1);
    });
    cursor.action.print();
    cursor.print_cursor_list();
}
