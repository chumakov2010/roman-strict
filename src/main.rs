mod cli;
mod roman;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_help();
        return ExitCode::SUCCESS;
    }

    match cli::parse(args) {
        Ok(options) => match run(options) {
            Ok(output) => {
                println!("{output}");
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(2)
            }
        },
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(options: cli::Options) -> Result<String, String> {
    match options.target {
        cli::Target::Int => roman::parse(&options.value)
            .map(|value| value.to_string())
            .map_err(|error| error.to_string()),
        cli::Target::Roman => {
            let value = options
                .value
                .parse::<u32>()
                .map_err(|_| format!("not an integer: {}", options.value))?;
            roman::to_roman(value).map_err(|error| error.to_string())
        }
    }
}

fn print_help() {
    println!("usage: roman <value> --to <int|roman>");
    println!("example: roman MCMXCIV --to int");
}
