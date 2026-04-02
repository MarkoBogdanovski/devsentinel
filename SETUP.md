# 🔧 DevSentinel Setup Guide

Complete setup instructions for running DevSentinel.

## Prerequisites

### Rust Installation

DevSentinel requires Rust 1.70 or later. Install from https://rustup.rs/:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:

```bash
rustc --version  # Should show 1.70+
cargo --version
```

### System Requirements

| Requirement | Minimum | Recommended |
|------------|---------|------------|
| RAM | 256 MB | 512 MB+ |
| Disk Space | 1 GB | 2 GB+ |
| CPU | 1 GHz | 2 GHz+ |
| OS | Linux/macOS/Windows | Linux/macOS |

### Network Access (Real Mode Only)

- Local network scanning requires network interface access
- HTTP proxy needs to listen on `127.0.0.1:8080`
- AI analysis requires internet for Gemini API calls

## Installation Steps

### 1. Get the Code

```bash
# Navigate to project directory
cd devsentinel
```

### 2. Install Dependencies

Cargo will automatically download and compile dependencies:

```bash
cargo build --release
```

This will take 2-5 minutes depending on your internet speed.

Verify build succeeded:

```bash
ls -la target/release/devsentinel
```

### 3. Environment Setup

#### Demo Mode (Recommended First)

No setup needed! Just run:

```bash
cargo run -- --demo
```

This loads sample data and doesn't require any API keys.

#### Real Mode

**Option A: Export Environment Variable (Temporary)**

```bash
# Linux/macOS
export GEMINI_API_KEY="your-api-key-here"
cargo run

# Windows PowerShell
$env:GEMINI_API_KEY="your-api-key-here"
cargo run

# Windows Command Prompt
set GEMINI_API_KEY=your-api-key-here
cargo run
```

**Option B: Create .env File (Persistent)**

Create `.env` in project root:

```bash
echo 'GEMINI_API_KEY="your-api-key-here"' > .env
```

Then load with:

```bash
# Linux/macOS (Bash)
source .env
cargo run

# Or use direnv (recommended)
direnv allow
cargo run
```

**Option C: System Environment Variable (Most Persistent)**

Linux/macOS:
```bash
echo 'export GEMINI_API_KEY="your-api-key-here"' >> ~/.bashrc
source ~/.bashrc
```

Windows:
- Settings → Environment Variables
- New User Variable: `GEMINI_API_KEY`
- Value: Your API key
- Restart terminal

### 4. Get Gemini API Key (Optional)

For real AI analysis without API key, the app will use fallback local analysis.

To get a free Gemini API key:

1. Go to https://aistudio.google.com
2. Click "Get API Key"
3. Create new API key (select default project)
4. Copy the key
5. Set `GEMINI_API_KEY` environment variable

**Free tier includes:**
- 60 requests per minute
- 1,500 requests per day
- Generous for testing/development

## Running the Application

### Demo Mode (Recommended First)

```bash
cargo run -- --demo
```

Features:
- ✅ No network access needed
- ✅ No API key required
- ✅ Instant startup with sample data
- ✅ Perfect for learning the UI

### Real Mode

```bash
# With API key
export GEMINI_API_KEY="your-key"
cargo run

# Without API key (uses fallback analysis)
cargo run
```

### Production Binary

Build optimized binary:

```bash
cargo build --release
```

Run directly:

```bash
./target/release/devsentinel --demo
./target/release/devsentinel
```

## Troubleshooting

### Build Errors

**Error: "could not compile devsentinel"**

1. Update Rust:
```bash
rustup update
```

2. Clean build:
```bash
cargo clean
cargo build --release
```

3. Check dependency compatibility:
```bash
cargo tree
```

**Error: "linker `cc` not found"**

Install build tools:

- **Ubuntu/Debian**: `sudo apt-get install build-essential`
- **macOS**: `xcode-select --install`
- **Fedora**: `sudo dnf install gcc`
- **Windows**: Install Visual Studio Build Tools

### Runtime Errors

**"Port 8080 already in use"**

```bash
# Find process using port 8080
lsof -i :8080          # macOS/Linux
netstat -ano | grep 8080  # Windows

# Kill the process or edit config.rs to use different port
```

**"Permission denied" during network scan**

Network scanning may require elevated privileges:

```bash
# Linux/macOS
sudo cargo run

# Windows (Run as Administrator)
# Right-click Command Prompt → Run as Administrator
# Then run: cargo run
```

**"Invalid CIDR" error**

Ensure scan range is valid `/24` network:

```rust
// Good
"192.168.0.0/24"
"10.0.0.0/24"
"172.16.0.0/24"

// Bad
"192.168.0.0/16"  // Not /24
"192.168.0.1/24"  // Not network address
```

**Gemini API errors**

Check API key validity:

```bash
# Test API key
curl "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key=YOUR_KEY" \
  -H "Content-Type: application/json" \
  -d '{"contents":[{"parts":[{"text":"test"}]}]}'
```

### UI/Display Issues

**"Terminal too small"**

Minimum terminal size: 80×24 characters

Resize terminal to larger size.

**"Garbled characters"**

Terminal doesn't support Unicode. Try:

```bash
# Set UTF-8 locale
export LANG=en_US.UTF-8
export LC_ALL=en_US.UTF-8
cargo run
```

**"Colors not displaying"**

Terminal color support issue:

```bash
# Force color output
COLORTERM=truecolor cargo run
```

## Configuration

### Editing Configuration

Edit `src/config.rs`:

```rust
pub struct Config {
    pub proxy_port: u16,           // Change from 8080
    pub scan_range: String,        // Change from 192.168.0.0/24
    pub scan_ports: Vec<u16>,      // Add/remove ports
    pub scan_timeout_ms: u64,      // Increase timeout for slow networks
    pub gemini_api_key: Option<String>,
}
```

After editing, rebuild:

```bash
cargo build --release
```

### Useful Configurations

**Slow Network Scanning:**
```rust
pub scan_timeout_ms: u64 = 2000, // Increased from 500
```

**Different Scan Range:**
```rust
pub scan_range: String = "10.0.0.0/24".to_string(),
```

**Different Proxy Port:**
```rust
pub proxy_port: u16 = 9090,  // Instead of 8080
```

## Development

### Running Tests

```bash
cargo test
cargo test -- --nocapture  # Show output
```

### Code Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

### Debugging

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Set log level
RUST_LOG=info,devsentinel=debug cargo run
```

## Performance Optimization

### Build Speed

```bash
# Incremental builds (faster)
cargo build

# Full release build (slower, optimized)
cargo build --release

# Link-time optimization (even slower)
cargo build --release -Z strip=symbols
```

### Runtime Performance

Set release profile in Cargo.toml:

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

## Security Considerations

### API Key Safety

🔒 **Never commit API keys to version control:**

```bash
# Add to .gitignore
echo ".env" >> .gitignore
echo "GEMINI_API_KEY" >> .gitignore
```

### Network Scanning Permissions

- Network scanning may need root/admin
- Only scan networks you have permission to scan
- Unauthorized scanning may be illegal

### HTTPS Traffic

Current implementation supports HTTP only:
- ✅ Captures HTTP traffic
- ❌ Cannot MITM HTTPS (would require certificate spoofing)

## Next Steps

1. **Try Demo Mode**: `cargo run -- --demo`
2. **Read the Code**: Explore `src/` directory
3. **Experiment**: Try real mode with your network
4. **Customize**: Edit configuration for your needs
5. **Extend**: Add new modules or features

## Support

### Common Issues

See "Troubleshooting" section above.

### Learning Resources

- Tokio: https://tokio.rs
- Ratatui: https://github.com/ratatui-org/ratatui
- Hyper: https://hyper.rs

### File Structure

```
devsentinel/
├── src/
│   ├── main.rs          # Entry point
│   ├── app.rs           # State management
│   ├── config.rs        # Configuration
│   ├── core/            # Core types & event system
│   ├── modules/         # HTTP, Network, AI
│   ├── tui/             # Terminal UI
│   └── demo/            # Sample data
├── Cargo.toml           # Dependencies & metadata
├── Cargo.lock           # Lock file (auto-generated)
├── README.md            # Quick start
├── SETUP.md             # This file
└── target/              # Build output (auto-generated)
```

---

**Happy hacking! 🚀**
