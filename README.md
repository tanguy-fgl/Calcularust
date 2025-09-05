# CalculaRust

A simple web calculator with Rust backend and HTML/CSS/JavaScript interface.

## Features

- Basic arithmetic operations: `+`, `-`, `*`, `/`
- Responsive web interface
- REST API for calculations
- Operation logs in console

## Installation and Usage

### Prerequisites
- Rust 1.70+
- Web browser

### Launch
```bash
cargo run
```

The application will be accessible at http://localhost:3030

## Structure

```
calculatorApp/
├── src/main.rs        # Hyper server + calculator
├── static/
│   ├── index.html     # User interface
│   ├── style.css      # Styles
│   └── script.js      # Frontend logic
└── Cargo.toml         # Dependencies
```

## API

### POST /api/calculate
```json
{
  "expression": "2+3*4"
}
```

Response:
```json
{
  "result": "14",
  "error": null
}
```

## Usage

### Web interface
- Click buttons to input expression
- Use `=` to calculate
- `C` clears all, `⌫` deletes last character

### Keyboard
- Numbers: `0-9`
- Operators: `+`, `-`, `*`, `/`
- Calculate: `Enter` or `=`
- Clear: `Escape` (all) or `Backspace` (last)
- Decimal: `.`

## Dependencies

- `tokio`: Async runtime
- `hyper`: HTTP server
- `serde`: JSON serialization
- `chrono`: Timestamps for logs

## Calculation Examples

- `2+3` → `5`
- `10-4*2` → `2`
- `15/3` → `5`
- `2.5*4` → `10`

Logs appear in console:
```
📊 [14:32:15] 2+3*4 = 14
❌ [14:32:20] 5/0 -> Division by zero
```
