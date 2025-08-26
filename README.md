# Crypto Price CLI 🪙

A fast, beautiful command-line tool to fetch real-time cryptocurrency prices and 24-hour changes from CoinGecko API.

## Features ✨

- 🚀 **Fast & Reliable**: Built with Rust for maximum performance
- 🌈 **Beautiful Output**: Color-coded price changes with emojis
- 📊 **Multiple Formats**: Human-readable tables or JSON output
- 🪙 **Wide Support**: Supports 50+ major cryptocurrencies
- 🔄 **Real-time Data**: Fetches live prices from CoinGecko API
- 📱 **Cross-platform**: Works on macOS, Linux, and Windows

## Installation

### Option 1: Build from Source

1. **Install Rust** (if you haven't already):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```

2. **Clone and build**:
   ```bash
   git clone <your-repo-url>
   cd crypto-price-cli
   cargo build --release
   ```

3. **Install globally** (optional):
   ```bash
   cargo install --path .
   ```

### Option 2: Download Pre-built Binary

Download the latest release for your platform from the [Releases](https://github.com/your-username/crypto-price-cli/releases) page.

## Usage

### Basic Usage

Fetch the price of a single cryptocurrency:

```bash
crypto-price BTC
```

**Output:**
```
🪙 Cryptocurrency Price
──────────────────────────────────────────────────
Symbol:    BTC
Price:     $110330.00
24h Change: 📉 -1.17%
──────────────────────────────────────────────────
```

### Multiple Cryptocurrencies

Fetch prices for multiple cryptocurrencies at once:

```bash
crypto-price BTC ETH SOL
```

**Output:**
```
🪙 Cryptocurrency Prices
──────────────────────────────────────────────────────────────────────
Symbol   Price (USD)     24h Change     
──────────────────────────────────────────────────────────────────────
BTC      $110330.00      📉 -1.17%
ETH      $4436.43        📉 -3.35%
SOL      $188.82         📉 -5.21%
──────────────────────────────────────────────────────────────────────
```

### JSON Output

Get machine-readable JSON output:

```bash
crypto-price BTC --json
```

**Output:**
```json
{
  "change_24h_percent": -1.170638428165446,
  "formatted_change": "📉 -1.17%",
  "formatted_price": "$110330.00",
  "price_usd": 110330.0,
  "symbol": "BTC"
}
```

For multiple cryptocurrencies:

```bash
crypto-price BTC ETH SOL --json
```

**Output:**
```json
[
  {
    "change_24h_percent": -1.170638428165446,
    "formatted_change": "📉 -1.17%",
    "formatted_price": "$110330.00",
    "price_usd": 110330.0,
    "symbol": "BTC"
  },
  {
    "change_24h_percent": -3.3529411764705883,
    "formatted_change": "📉 -3.35%",
    "formatted_price": "$4436.43",
    "price_usd": 4436.43,
    "symbol": "ETH"
  },
  {
    "change_24h_percent": -5.210526315789474,
    "formatted_change": "📉 -5.21%",
    "formatted_price": "$188.82",
    "price_usd": 188.82,
    "symbol": "SOL"
  }
]
```

## Supported Cryptocurrencies

The tool supports 50+ major cryptocurrencies including:

| Symbol | Name | Symbol | Name |
|--------|------|--------|------|
| BTC | Bitcoin | ETH | Ethereum |
| SOL | Solana | ADA | Cardano |
| DOT | Polkadot | LINK | Chainlink |
| UNI | Uniswap | LTC | Litecoin |
| BCH | Bitcoin Cash | XRP | Ripple |
| DOGE | Dogecoin | SHIB | Shiba Inu |
| AVAX | Avalanche | MATIC | Polygon |
| ATOM | Cosmos | NEAR | NEAR Protocol |
| FTM | Fantom | ALGO | Algorand |
| XLM | Stellar | VET | VeChain |
| HBAR | Hedera | ICP | Internet Computer |
| THETA | Theta Network | FIL | Filecoin |
| TRX | Tron | ETC | Ethereum Classic |
| XMR | Monero | CAKE | PancakeSwap |
| AAVE | Aave | MKR | Maker |
| COMP | Compound | SUSHI | SushiSwap |
| CRV | Curve DAO | YFI | Yearn.finance |
| SNX | Synthetix | 1INCH | 1inch |
| BAT | Basic Attention | ZRX | 0x Protocol |
| ENJ | Enjin Coin | MANA | Decentraland |
| SAND | The Sandbox | AXS | Axie Infinity |
| CHZ | Chiliz | FLOW | Flow |
| EGLD | MultiversX | | |

*Don't see your favorite crypto? The tool also supports any valid CoinGecko coin ID.*

## Command Line Options

```
A CLI tool to fetch real-time cryptocurrency prices

Usage: crypto-price [OPTIONS] <SYMBOL>...

Arguments:
  <SYMBOL>...  Cryptocurrency symbols to fetch prices for (e.g., BTC, ETH, SOL)

Options:
  -j, --json     Output in JSON format
  -h, --help     Print help
  -V, --version  Print version
```

## Examples

### Portfolio Tracking
```bash
# Check your portfolio
crypto-price BTC ETH SOL LINK UNI

# Export to JSON for further processing
crypto-price BTC ETH SOL --json > portfolio.json
```

### Price Monitoring
```bash
# Quick price check
crypto-price BTC

# Multiple altcoins
crypto-price ETH SOL ADA DOT AVAX
```

### Integration with Other Tools
```bash
# Use with jq for specific data extraction
crypto-price BTC --json | jq '.price_usd'

# Use in shell scripts
PRICE=$(crypto-price BTC --json | jq -r '.price_usd')
echo "Bitcoin price: \$${PRICE}"
```

## Technical Details

### Architecture

- **Language**: Rust 🦀
- **HTTP Client**: reqwest with async/await
- **JSON Parsing**: serde + serde_json
- **CLI Parsing**: clap v4
- **Colors**: colored crate
- **Runtime**: Tokio async runtime

### Project Structure

```
src/
├── main.rs     # CLI interface and formatting
├── api.rs      # CoinGecko API client
└── models.rs   # Data structures and error types
```

### API Rate Limits

This tool uses the free CoinGecko API which has the following limits:
- **Rate limit**: 10-30 calls/minute
- **No API key required**
- **Real-time data**: Updated every ~60 seconds

For production use with higher rate limits, consider upgrading to CoinGecko Pro API.

## Building for Different Platforms

### Cross-compilation

```bash
# For Linux
cargo build --release --target x86_64-unknown-linux-gnu

# For Windows
cargo build --release --target x86_64-pc-windows-gnu

# For macOS (Intel)
cargo build --release --target x86_64-apple-darwin

# For macOS (Apple Silicon)
cargo build --release --target aarch64-apple-darwin
```

### Binary Size Optimization

The release binary is optimized for size. To further reduce binary size:

```bash
# Install cargo-bloat to analyze binary size
cargo install cargo-bloat

# Analyze what's taking up space
cargo bloat --release

# Strip debug symbols (Linux/macOS)
strip target/release/crypto-price
```

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Error Handling

The tool provides clear error messages for common issues:

```bash
# Invalid symbol
$ crypto-price INVALID
❌ Cryptocurrency 'INVALID' not found

# Network issues
$ crypto-price BTC
❌ Network error: Connection timeout

# API issues
$ crypto-price BTC
❌ API request failed with status: 429
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [CoinGecko](https://www.coingecko.com/) for providing the free cryptocurrency API
- [Rust](https://www.rust-lang.org/) community for the amazing ecosystem
- All the open-source libraries that make this project possible

---

**Happy trading! 🚀**

*Disclaimer: This tool is for informational purposes only. Always do your own research before making investment decisions.*
