use clap::Parser;

/// CLI utility to directly access AI response for terminal specific queries
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    query: String,
    #[arg(short = 'n', long, default_value_t = 20)]
    history: usize,
}

fn main() {
    let cli = Cli::parse();
    println!("Hello, world!, {:#?}", cli);
}
