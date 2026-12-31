# prog64 - 64-bit Linear Genetic Programming (LGP) in Rust

A Rust project implementing a Linear Genetic Programming (LGP) algorithm where each program is encoded in a u64 integer and trained on the CartPole control environment.

## How It Works

- We fixed the max score to 50000 so the program might be slower, we chose 800 epochs to make sure to choose the best program.s
- Instruction encoding (9 bits): opcode (2 bits: +, -, *, protected /), result (1 bit: R[0] or R[1]), operand1 (3 bits), operand2 (3 bits).
- Registers: 6 registers in total - R[0] (where the result is stored) and R[1] as read/write, and R[2..6] fed by the CartPole state (x, x_dot, theta, theta_dot).
- 64-bit program: contains 7 instructions packed into a u64.
- Evolution (`lgp/src/main.rs`): population of 100 programs over a variable number of epochs (700 epochs for a granted score of 50000). At each epoch, an episode seed is drawn to evaluate all programs on the same initial state, the top 10 are kept, and the other 90 are cloned from the top 10 and mutated using an XOR (the number of mutated bits is determined by the `NB_MUTATED_BITS` variable). All parameters are configurable in `lgp/src/main.rs`.
- This code is scalable but we made the choices you can see above for our LGP, but know that you can change them.
- To change instruction size, or the size of diffrent components of and instruction, you can go to `env/src/lgp_instruction.rs` file, in which you can see at the beginning of the file many macros commented for the role of each one of them.
- For the result you can see it on the terminal at the end of execution.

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
