mod api;
mod models;

use api::CoinGeckoClient;
use clap::{Arg, Command};
use colored::*;
use models::CryptoError;

#[tokio::main]
async fn main() {
    let matches = Command::new("crypto-price")
        .version("0.1.0")
        .author("Your Name <your.email@example.com>")
        .about("A CLI tool to fetch real-time cryptocurrency prices")
        .arg(
            Arg::new("symbols")
                .help("Cryptocurrency symbols to fetch prices for (e.g., BTC, ETH, SOL)")
                .required(true)
                .num_args(1..)
                .value_name("SYMBOL"),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .short('j')
                .help("Output in JSON format")
                .action(clap::ArgAction::SetTrue),
        )
        .get_matches();

    let symbols: Vec<String> = matches
        .get_many::<String>("symbols")
        .unwrap()
        .map(|s| s.to_string())
        .collect();

    let json_output = matches.get_flag("json");

    if let Err(e) = run(symbols, json_output).await {
        eprintln!("{}", format!("❌ {}", e).red());
        std::process::exit(1);
    }
}

async fn run(symbols: Vec<String>, json_output: bool) -> Result<(), CryptoError> {
    let client = CoinGeckoClient::new();

    if symbols.len() == 1 {
        // Single symbol request
        let symbol = &symbols[0];
        let coin_data = client.get_price(symbol).await?;
        
        if json_output {
            print_json_single(&coin_data)?;
        } else {
            print_formatted_single(&coin_data);
        }
    } else {
        // Multiple symbols request
        let coin_data_list = client.get_multiple_prices(&symbols).await?;
        
        if json_output {
            print_json_multiple(&coin_data_list)?;
        } else {
            print_formatted_multiple(&coin_data_list);
        }
    }

    Ok(())
}

fn print_formatted_single(coin_data: &models::FormattedCoinData) {
    println!();
    println!("{}", "🪙 Cryptocurrency Price".bold().cyan());
    println!("{}", "─".repeat(50).dimmed());
    
    println!(
        "{:<10} {}",
        "Symbol:".bold(),
        coin_data.symbol.bold().yellow()
    );
    
    println!(
        "{:<10} {}",
        "Price:".bold(),
        coin_data.formatted_price().bold().green()
    );
    
    let change_text = coin_data.formatted_change();
    let colored_change = match coin_data.change_color() {
        "green" => change_text.green(),
        "red" => change_text.red(),
        _ => change_text.white(),
    };
    
    println!(
        "{:<10} {}",
        "24h Change:".bold(),
        colored_change.bold()
    );
    
    println!("{}", "─".repeat(50).dimmed());
    println!();
}

fn print_formatted_multiple(coin_data_list: &[models::FormattedCoinData]) {
    println!();
    println!("{}", "🪙 Cryptocurrency Prices".bold().cyan());
    println!("{}", "─".repeat(70).dimmed());
    println!(
        "{:<8} {:<15} {:<15}",
        "Symbol".bold(),
        "Price (USD)".bold(),
        "24h Change".bold()
    );
    println!("{}", "─".repeat(70).dimmed());

    for coin_data in coin_data_list {
        let change_text = coin_data.formatted_change();
        let colored_change = match coin_data.change_color() {
            "green" => change_text.green(),
            "red" => change_text.red(),
            _ => change_text.white(),
        };

        println!(
            "{:<8} {:<15} {}",
            coin_data.symbol.yellow(),
            coin_data.formatted_price().green(),
            colored_change
        );
    }

    println!("{}", "─".repeat(70).dimmed());
    println!();
}

fn print_json_single(coin_data: &models::FormattedCoinData) -> Result<(), CryptoError> {
    let json_data = serde_json::json!({
        "symbol": coin_data.symbol,
        "price_usd": coin_data.price,
        "change_24h_percent": coin_data.change_24h,
        "formatted_price": coin_data.formatted_price(),
        "formatted_change": coin_data.formatted_change()
    });

    println!("{}", serde_json::to_string_pretty(&json_data)?);
    Ok(())
}

fn print_json_multiple(coin_data_list: &[models::FormattedCoinData]) -> Result<(), CryptoError> {
    let json_data: Vec<serde_json::Value> = coin_data_list
        .iter()
        .map(|coin_data| {
            serde_json::json!({
                "symbol": coin_data.symbol,
                "price_usd": coin_data.price,
                "change_24h_percent": coin_data.change_24h,
                "formatted_price": coin_data.formatted_price(),
                "formatted_change": coin_data.formatted_change()
            })
        })
        .collect();

    println!("{}", serde_json::to_string_pretty(&json_data)?);
    Ok(())
}
