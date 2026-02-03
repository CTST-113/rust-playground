use std::path::PathBuf;

use clap::{
    Arg, ArgAction, Command, arg, command, value_parser
};

fn main() {
    let matches = command!()    // requries `cargo` feature
        // 1. an optional positional arg, accept input value witout '-'
        .arg(arg!([NAME] "Optional name to operate on"))
        // // if positional arg is required
        // .arg(arg!(<NAME> "Required name to operate on"))
        // 2. an option with value, <xx> is the input value it takes
        .arg(
            arg!(
                -c --config <FILE> "Set a custom config file"
                // // if only short tag is wanted
                // config: -c <FILE> "Set a custom config file"
            )
            .required(false)
            .value_parser(value_parser!(PathBuf)),
        )
        // 3. an option needed to count, the value is the count
        .arg(arg!(
            -d --debug ... "Turn debugging information on"
        ))
        // 4. subcommand
        .subcommand(
            Command::new("test")
                .about("does testing things")
                .arg(arg!(
                    -l --list "list test value"
                )
                .action(ArgAction::SetTrue),
            )
        )
        .get_matches();

    if let Some(name) = matches.get_one::<String>("NAME") {
        println!("Value for NAME: {name}");
    }

    if let Some(config_path) = matches.get_one::<PathBuf>("config") {
        println!("Value for config: {}", config_path.display());
    }

    match matches
        .get_one::<u8>("debug")
        .expect("Counts are defaulted")
    {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is kind of on"),
        2 => println!("Debug mode is on"),
        _ => println!("Don't be crazy"),
    }

    if let Some(matches) = matches.subcommand_matches("test") {
        if matches.get_flag("list") {
            println!("Printing testing lists...");
        } else {
            println!("Not printing testing lists...");
        }
    }
}