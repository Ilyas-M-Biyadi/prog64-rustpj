# prog64 - 64-bit Linear Genetic Programming (LGP) in Rust

A Rust project implementing a Linear Genetic Programming (LGP) algorithm where each program is encoded in a u64 integer and trained on the CartPole control environment.

## How It Works

- Instruction encoding (9 bits): opcode (2 bits: +, -, *, protected /), result (1 bit: R[0] or R[1]), operand1 (3 bits), operand2 (3 bits).
- Registers: 6 registers in total - R[0] (where the result is stored) and R[1] as read/write, and R[2..6] fed by the CartPole state (x, x_dot, theta, theta_dot).
- 64-bit program: contains 7 instructions packed into a u64.
- Evolution (`lgp/src/main.rs`): population of 100 programs over a variable number of epochs. At each epoch, an episode seed is drawn to evaluate all programs on the same initial state, the top 10 are kept, and the other 90 are cloned from the top 10 and mutated using an XOR (the number of mutated bits is determined by the `NB_MUTATED_BITS` variable). All parameters are configurable in `lgp/src/main.rs`.

## Commands

### Prerequisites
- Rust / Cargo

### Run Training
```bash
cargo run --release
```
(In debug mode: `cargo run`.)

### Run Tests
```bash
# All tests (unit, integration, and doc-tests)
cargo test
```

### Generate Documentation
```bash
cargo doc --no-deps --open # Remove --no-deps if you want to view dependency docs
```
(To also include private items, e.g. in the `prog64` binary: `cargo doc --no-deps --document-private-items --open`.)

## License
This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for more details.
