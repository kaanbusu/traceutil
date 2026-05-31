use std::env;
use std::process;

mod parser;
mod analyzer;
mod filter;
mod stats;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: traceutil <command> [options]");
        eprintln!("Commands: analyze, filter, stats");
        process::exit(1);
    }
    
    let command = &args[1];
    
    match command.as_str() {
        "analyze" => {
            if args.len() < 3 {
                eprintln!("Usage: traceutil analyze <logfile>");
                process::exit(1);
            }
            analyzer::analyze(&args[2]);
        }
        "filter" => {
            if args.len() < 3 {
                eprintln!("Usage: traceutil filter <logfile>");
                process::exit(1);
            }
            filter::filter(&args[2]);
        }
        "stats" => {
            if args.len() < 3 {
                eprintln!("Usage: traceutil stats <logfile>");
                process::exit(1);
            }
            stats::generate_stats(&args[2]);
        }
        _ => {
            eprintln!("Unknown command: {}", command);
            process::exit(1);
        }
    }
}