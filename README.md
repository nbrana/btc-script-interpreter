# Bitcoin Script Interpreter (Rust)

Standalone Bitcoin Script interpreter for text scripts.

## Features

- Parses script files with:
  - opcodes like `OP_DUP`, `OP_ADD`, `OP_HASH160`
  - decimal integers (`-1`, `0`, `1`, ...)
  - hex pushes (`0x001122...`)
  - quoted strings (`"hello"`)
- Supports control flow (`OP_IF`, `OP_NOTIF`, `OP_ELSE`, `OP_ENDIF`)
- Implements common stack, arithmetic, comparison, and hash opcodes
- Prints the final stack after execution

## Usage

```bash
cargo run -- path/to/script.txt
```

Preload initial stack values (useful for separate unlocking/locking script simulation):

```bash
cargo run -- path/to/script.txt --stack 1 --stack 0x616263 --stack '"hello"'
```

Hex-only output:

```bash
cargo run -- path/to/script.txt --hex-only
```

## Example script

```text
# Add two numbers
2 3 OP_ADD

# Duplicate and hash
OP_DUP OP_SHA256
```

Run the included self-contained P2PKH-like example:

```bash
cargo run -- examples/p2pkh_like.script
```

## Notes

- Signature and transaction-context opcodes (`OP_CHECKSIG`, `OP_CHECKMULTISIG`, `OP_CHECKLOCKTIMEVERIFY`, `OP_CHECKSEQUENCEVERIFY`) are parsed but intentionally return runtime errors in this standalone interpreter because they require full transaction context.
