# WASM Crypto Module for Banking System

This is a WebAssembly module written in Rust that provides cryptographic and validation utilities for the banking system. It can be used in both the frontend (React) and backend (Rust) applications.

## Features

### Password Validation
- **`validate_password_strength(password: string)`**: Validates password strength and returns a score (0-100) with suggestions for improvement.

### Cryptographic Functions
- **`sha256_hash(input: string)`**: Computes SHA-256 hash of a string
- **`encode_base64(data: string)`**: Encodes data to base64
- **`decode_base64(encoded: string)`**: Decodes base64 data

### Banking Validations
- **`validate_account_number(account_number: string)`**: Validates account number format (10-16 digits)
- **`validate_iban(iban: string)`**: Validates International Bank Account Number format
- **`validate_email(email: string)`**: Validates email format
- **`calculate_transaction_checksum(amount: number, account_from: string, account_to: string)`**: Generates checksum for transaction validation

### Financial Calculations
- **`calculate_simple_interest(principal: number, rate: number, time: number)`**: Calculates simple interest
- **`calculate_compound_interest(principal: number, rate: number, time: number, frequency: number)`**: Calculates compound interest
- **`format_currency(amount: number, currency: string)`**: Formats currency amount

### Utilities
- **`generate_transaction_id()`**: Generates a unique transaction ID
- **`log(message: string)`**: Logs message to browser console

## Building

### Prerequisites
- Rust 1.70+
- wasm-pack

### Build Commands

```bash
# Build for web (generates JS bindings for browsers)
./build.sh

# Or manually:
wasm-pack build --target web --release

# Build for Node.js
wasm-pack build --target nodejs --out-dir pkg-node --release

# Build for bundlers (webpack, rollup, etc.)
wasm-pack build --target bundler --out-dir pkg-bundler --release
```

## Usage

### In React Frontend

```javascript
import init, * as wasm from './wasm-crypto/pkg/wasm_crypto.js';

async function setupWasm() {
  await init();

  // Validate password
  const result = wasm.validate_password_strength("MyPassword123!");
  console.log("Password strength:", result);

  // Validate account number
  const isValid = wasm.validate_account_number("1234567890");
  console.log("Account valid:", isValid);

  // Calculate interest
  const interest = wasm.calculate_simple_interest(1000, 5, 2);
  console.log("Interest:", interest);
}

setupWasm();
```

### In Rust Backend

```rust
use wasm_crypto::{validate_account_number, sha256_hash};

fn main() {
    // Use the WASM module functions directly
    let is_valid = validate_account_number("1234567890");
    println!("Account valid: {}", is_valid);

    let hash = sha256_hash("data");
    println!("Hash: {}", hash);
}
```

## Testing

```bash
cargo test
```

## Optimizations

The build is optimized for size:
- **opt-level = "z"**: Maximum size optimization
- **LTO enabled**: Link-time optimization
- **Strip symbols**: Removes debug symbols
- **Single codegen unit**: Better optimization at the cost of compile time

## Security Notes

- All validation functions are client-side only and should NOT replace server-side validation
- Cryptographic operations use well-tested libraries (sha2, base64)
- Password validation provides feedback but does not enforce policy (enforce on server)

## Integration with Kubernetes

The WASM module is automatically copied into Docker images during build:
- Frontend: Copied to `/app/wasm/` and served via Nginx
- Backend: Linked as a Rust library

## License

Part of the Banking System project.
