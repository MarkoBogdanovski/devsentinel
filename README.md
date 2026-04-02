# 🛡️ DevSentinel

**Terminal-based Security and Observability Tool** written in Rust.

DevSentinel is a production-grade TUI application that captures HTTP traffic, scans local networks, and analyzes logs using Google Gemini AI.

## 🎯 Features

- **HTTP Proxy**: Capture and analyze real HTTP traffic on `127.0.0.1:8080`
- **Network Scanner**: Discover active devices and open ports on your network
- **AI Analysis**: Intelligent traffic analysis with Google Gemini API (with fallback)
- **Log Viewer**: Browse and filter HTTP logs in real-time
- **Demo Mode**: Run with sample data using `--demo` flag
- **Production-Ready**: Proper async/await, error handling, and modular architecture

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ (https://rustup.rs/)
- Google Gemini API key (optional, for real AI analysis)

### Installation

```bash
# Clone or download the project
cd devsentinel

# Build the project
cargo build --release

# Run in demo mode (no API key needed)
cargo run -- --demo

# Run in real mode (requires network access)
cargo run
```

### Environment Setup

For real mode with AI analysis, set your Gemini API key:

```bash
# Linux/macOS
export GEMINI_API_KEY="your-api-key-here"
cargo run

# Windows (PowerShell)
$env:GEMINI_API_KEY="your-api-key-here"
cargo run

# Windows (Command Prompt)
set GEMINI_API_KEY=your-api-key-here
cargo run
```

## 📖 Usage

### Demo Mode

Run with sample data (no configuration needed):

```bash
cargo run -- --demo
```

Features pre-loaded with 30+ HTTP logs and 7 sample devices.

### Real Mode

Run with actual network monitoring:

```bash
cargo run
```

Then from the menu:
- **[1]** Start HTTP Proxy - Listen for traffic on 127.0.0.1:8080
- **[2]** Run Network Scan - Scan 192.168.0.0/24 for active hosts
- **[3]** View Logs - Browse captured HTTP requests
- **[4]** AI Analysis - Analyze traffic with Gemini AI
- **[q]** Quit - Exit application

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `1-4` | Navigate between screens |
| `q` / `Esc` | Quit application |
| `Ctrl+C` | Emergency shutdown |
| `/` | Filter logs (LogViewer) |

## 🏗️ Architecture

```
devsentinel/
├── src/
│   ├── main.rs              # Entry point
│   ├── app.rs               # Application state
│   ├── config.rs            # Configuration
│   ├── core/
│   │   ├── models.rs        # Data structures
│   │   ├── event_bus.rs     # Event system
│   │   └── event_handler.rs # Main event loop
│   ├── modules/
│   │   ├── http_proxy.rs    # HTTP proxy implementation
│   │   ├── network_scanner.rs # TCP network scanner
│   │   └── ai_analyzer.rs   # Gemini AI integration
│   ├── tui/
│   │   ├── ui.rs            # UI rendering
│   │   ├── events.rs        # Event handling
│   │   ├── layout.rs        # Layout utilities
│   │   └── mod.rs           # TUI orchestration
│   └── demo/
│       ├── sample_logs.rs   # Sample HTTP logs
│       └── sample_devices.rs # Sample network devices
├── Cargo.toml               # Dependencies
└── README.md                # This file
```

## 🧠 How It Works

### Event-Driven Architecture

DevSentinel uses a tokio-based event bus system:

1. **UI Layer** (TUI) captures user input
2. **Event Bus** processes events asynchronously
3. **Modules** (Proxy, Scanner, AI) emit results as events
4. **AppState** maintains centralized state
5. **UI** re-renders based on state changes

### HTTP Proxy Module

- Listens on `127.0.0.1:8080`
- Forwards HTTP requests to destination
- Captures: method, URI, status, latency, domain
- Stores logs in in-memory circular buffer (1000 max)

### Network Scanner Module

- Scans configurable CIDR range (default: `192.168.0.0/24`)
- Tests ports: 80, 443, 3000, 8080, 22, 5432
- 500ms timeout per connection
- Emits `ScanResult` for each open port found

### AI Analyzer Module

**With API Key:**
- Calls Google Gemini API endpoint
- Prompt: Analyze HTTP traffic for security issues
- Returns structured JSON: `{risk, reason, recommendation}`

**Fallback (No API):**
- Performs local analysis without API calls
- Counts errors, slow requests, domain frequency
- Generates risk assessment based on heuristics

## 🔧 Configuration

Edit `src/config.rs` to customize:

```rust
pub struct Config {
    pub proxy_port: u16,           // Default: 8080
    pub scan_range: String,        // Default: "192.168.0.0/24"
    pub scan_ports: Vec<u16>,      // Default: [80, 443, 3000, 8080, 22, 5432]
    pub scan_timeout_ms: u64,      // Default: 500
    pub gemini_api_key: Option<String>, // From env GEMINI_API_KEY
}
```

## 🎨 UI Screens

### Menu
Main navigation - start proxy, scan, view logs, or analyze.

### HTTP Logger
Live table of captured requests with status code highlighting:
- **Green**: 2xx (Success)
- **Yellow**: 3xx (Redirect)
- **Red**: 4xx/5xx (Error)

### Network Scanner
List of discovered devices with open ports.

### Log Viewer
Scrollable list of all HTTP requests with filtering.

### AI Analysis
Structured security insights with risk level and recommendations.

## 📊 Demo Data

### Sample Logs (30+)
- Normal API requests (200s)
- Error responses (403, 404, 500)
- Slow requests (>1000ms)
- Suspicious domains (fake)
- Repeated failed attempts

### Sample Devices (7)
- Router (192.168.1.1)
- Dev machine (192.168.1.10)
- Database server (192.168.1.25)
- Web server (192.168.1.42)
- Windows machine (192.168.1.100)
- Mobile hotspot (192.168.1.55)
- Unknown service (192.168.1.77)

## 🔒 Security Notes

- **HTTP Only**: Current proxy supports HTTP only (no HTTPS MITM)
- **Local Network**: Scanner is local network only
- **API Key**: Keep `GEMINI_API_KEY` secret; use `.env` or secure vaults
- **Raw Sockets**: Requires appropriate permissions for network scanning
- **Graceful Shutdown**: Use Ctrl+C or menu quit to cleanup

## 🐛 Troubleshooting

### "Permission denied" on Network Scan
Some systems require elevated privileges for raw socket access:

```bash
sudo cargo run
```

### "Connection refused" on HTTP Proxy
Port 8080 may be in use. Edit `src/config.rs` to change the port.

### "Invalid CIDR format"
Only `/24` networks are supported. Use format: `192.168.0.0/24`

### "Gemini API error"
- Check `GEMINI_API_KEY` environment variable is set
- Verify API key is valid and has quota
- Check internet connectivity

## 📈 Performance

- **Memory**: ~50-100 MB (depending on log volume)
- **CPU**: <1% idle, <5% active scanning
- **Network Scan**: ~5-10 seconds for /24 network
- **Logs**: Circular buffer stores up to 1000 latest requests

## 🧪 Testing

Run the network scanner tests:

```bash
cargo test network_scanner --lib
```

## 📝 License

This project is provided as-is for educational and authorized security testing purposes.

## 🤝 Contributing

For improvements or bug reports, please ensure:
- Code compiles without warnings
- All async code is properly awaited
- Error handling is comprehensive
- UI rendering is responsive

## 🎓 Learning Resources

This project demonstrates:
- Async Rust with Tokio
- Terminal UI with Ratatui
- HTTP protocol handling with Hyper
- REST API integration with Reqwest
- Event-driven architecture
- Network programming with raw sockets
- Type-safe error handling with Result/anyhow

---

**Built with ❤️ in Rust** - DevSentinel v0.1.0
