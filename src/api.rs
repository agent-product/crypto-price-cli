use crate::models::{CoinGeckoResponse, CryptoError, FormattedCoinData};
use reqwest::Client;
use std::collections::HashMap;

/// CoinGecko API client
pub struct CoinGeckoClient {
    client: Client,
    base_url: String,
}

impl CoinGeckoClient {
    /// Create a new CoinGecko API client
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "https://api.coingecko.com/api/v3".to_string(),
        }
    }

    /// Fetch price data for a cryptocurrency symbol
    pub async fn get_price(&self, symbol: &str) -> Result<FormattedCoinData, CryptoError> {
        let coin_id = self.symbol_to_coin_id(symbol);
        let url = format!(
            "{}/simple/price?ids={}&vs_currencies=usd&include_24hr_change=true",
            self.base_url, coin_id
        );

        let response = self
            .client
            .get(&url)
            .header("User-Agent", "crypto-price-cli/0.1.0")
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(CryptoError::NetworkError(format!(
                "API request failed with status: {}",
                response.status()
            )));
        }

        let coin_data: CoinGeckoResponse = response.json().await?;

        if let Some(price_data) = coin_data.get(&coin_id) {
            Ok(FormattedCoinData::new(
                symbol.to_string(),
                price_data.usd,
                price_data.usd_24h_change,
            ))
        } else {
            Err(CryptoError::CoinNotFound(symbol.to_string()))
        }
    }

    /// Convert common cryptocurrency symbols to CoinGecko coin IDs
    fn symbol_to_coin_id(&self, symbol: &str) -> String {
        let symbol_upper = symbol.to_uppercase();
        
        // Map of common symbols to CoinGecko IDs
        let symbol_map: HashMap<&str, &str> = [
            ("BTC", "bitcoin"),
            ("ETH", "ethereum"),
            ("SOL", "solana"),
            ("ADA", "cardano"),
            ("DOT", "polkadot"),
            ("LINK", "chainlink"),
            ("UNI", "uniswap"),
            ("LTC", "litecoin"),
            ("BCH", "bitcoin-cash"),
            ("XRP", "ripple"),
            ("DOGE", "dogecoin"),
            ("SHIB", "shiba-inu"),
            ("AVAX", "avalanche-2"),
            ("MATIC", "matic-network"),
            ("ATOM", "cosmos"),
            ("NEAR", "near"),
            ("FTM", "fantom"),
            ("ALGO", "algorand"),
            ("XLM", "stellar"),
            ("VET", "vechain"),
            ("HBAR", "hedera-hashgraph"),
            ("ICP", "internet-computer"),
            ("THETA", "theta-token"),
            ("FIL", "filecoin"),
            ("TRX", "tron"),
            ("ETC", "ethereum-classic"),
            ("XMR", "monero"),
            ("CAKE", "pancakeswap-token"),
            ("AAVE", "aave"),
            ("MKR", "maker"),
            ("COMP", "compound-governance-token"),
            ("SUSHI", "sushi"),
            ("CRV", "curve-dao-token"),
            ("YFI", "yearn-finance"),
            ("SNX", "havven"),
            ("1INCH", "1inch"),
            ("BAT", "basic-attention-token"),
            ("ZRX", "0x"),
            ("ENJ", "enjincoin"),
            ("MANA", "decentraland"),
            ("SAND", "the-sandbox"),
            ("AXS", "axie-infinity"),
            ("CHZ", "chiliz"),
            ("FLOW", "flow"),
            ("EGLD", "elrond-erd-2"),
        ]
        .iter()
        .cloned()
        .collect();

        symbol_map
            .get(symbol_upper.as_str())
            .unwrap_or(&symbol.to_lowercase().as_str())
            .to_string()
    }

    /// Get multiple cryptocurrency prices at once
    pub async fn get_multiple_prices(&self, symbols: &[String]) -> Result<Vec<FormattedCoinData>, CryptoError> {
        let coin_ids: Vec<String> = symbols.iter()
            .map(|symbol| self.symbol_to_coin_id(symbol))
            .collect();

        let ids_param = coin_ids.join(",");
        let url = format!(
            "{}/simple/price?ids={}&vs_currencies=usd&include_24hr_change=true",
            self.base_url, ids_param
        );

        let response = self
            .client
            .get(&url)
            .header("User-Agent", "crypto-price-cli/0.1.0")
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(CryptoError::NetworkError(format!(
                "API request failed with status: {}",
                response.status()
            )));
        }

        let coin_data: CoinGeckoResponse = response.json().await?;
        let mut results = Vec::new();

        for (i, symbol) in symbols.iter().enumerate() {
            let coin_id = &coin_ids[i];
            if let Some(price_data) = coin_data.get(coin_id) {
                results.push(FormattedCoinData::new(
                    symbol.clone(),
                    price_data.usd,
                    price_data.usd_24h_change,
                ));
            }
        }

        if results.is_empty() {
            Err(CryptoError::CoinNotFound("No valid symbols found".to_string()))
        } else {
            Ok(results)
        }
    }
}

impl Default for CoinGeckoClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_to_coin_id() {
        let client = CoinGeckoClient::new();
        
        assert_eq!(client.symbol_to_coin_id("BTC"), "bitcoin");
        assert_eq!(client.symbol_to_coin_id("btc"), "bitcoin");
        assert_eq!(client.symbol_to_coin_id("ETH"), "ethereum");
        assert_eq!(client.symbol_to_coin_id("SOL"), "solana");
        
        // Test unknown symbol - should return lowercase version
        assert_eq!(client.symbol_to_coin_id("UNKNOWN"), "unknown");
    }
}
