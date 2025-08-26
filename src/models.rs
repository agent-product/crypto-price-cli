use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents the price data for a cryptocurrency from CoinGecko API
#[derive(Debug, Deserialize, Serialize)]
pub struct CoinPrice {
    /// Current price in USD
    pub usd: f64,
    /// 24-hour price change percentage
    pub usd_24h_change: Option<f64>,
}

/// Type alias for the CoinGecko API response
/// The API returns a HashMap where keys are coin IDs and values are CoinPrice structs
pub type CoinGeckoResponse = HashMap<String, CoinPrice>;

/// Represents a formatted cryptocurrency price for display
#[derive(Debug)]
pub struct FormattedCoinData {
    pub symbol: String,
    pub price: f64,
    pub change_24h: Option<f64>,
}

impl FormattedCoinData {
    /// Create a new FormattedCoinData instance
    pub fn new(symbol: String, price: f64, change_24h: Option<f64>) -> Self {
        Self {
            symbol: symbol.to_uppercase(),
            price,
            change_24h,
        }
    }

    /// Format the price as a currency string
    pub fn formatted_price(&self) -> String {
        format!("${:.2}", self.price)
    }

    /// Format the 24h change as a percentage string with appropriate color
    pub fn formatted_change(&self) -> String {
        match self.change_24h {
            Some(change) => {
                let percentage = format!("{:+.2}%", change);
                if change >= 0.0 {
                    format!("📈 {}", percentage)
                } else {
                    format!("📉 {}", percentage)
                }
            }
            None => "N/A".to_string(),
        }
    }

    /// Get the color for the 24h change (green for positive, red for negative)
    pub fn change_color(&self) -> &'static str {
        match self.change_24h {
            Some(change) if change >= 0.0 => "green",
            Some(_) => "red",
            None => "white",
        }
    }
}

/// Error types for the application
#[derive(Debug)]
pub enum CryptoError {
    /// Network or HTTP request error
    NetworkError(String),
    /// API response parsing error
    ParseError(String),
    /// Cryptocurrency not found
    CoinNotFound(String),
    /// General error
    General(String),
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CryptoError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            CryptoError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            CryptoError::CoinNotFound(symbol) => write!(f, "Cryptocurrency '{}' not found", symbol),
            CryptoError::General(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for CryptoError {}

impl From<reqwest::Error> for CryptoError {
    fn from(error: reqwest::Error) -> Self {
        CryptoError::NetworkError(error.to_string())
    }
}

impl From<serde_json::Error> for CryptoError {
    fn from(error: serde_json::Error) -> Self {
        CryptoError::ParseError(error.to_string())
    }
}
