# Learning Rust 🦀

I'm learning Rust through small examples I can run one at a time. I started with `Hello, world!` and then explored how Rust handles variables, types, and changes to a value.

All five exercises are in [src/main.rs](src/main.rs). This project uses Rust 2024 and has no external dependencies.

## Getting started

With Rust, Cargo, and Git installed, clone the repository and run the main program.

```sh
git clone https://github.com/diditeko/rust-learning.git
cd rust-learning
cargo run
```

The main program prints `Hello, world!`. Each exercise is a separate `#[test]` function. To run all five and see what they print, use the following command.

```sh
cargo test -- --show-output
```

These exercises use `println!` without assertions. A passing test means the function finished without panicking. Read the output to check whether it matches your expectations.

## Exercises

| Function | What I'm learning |
| --- | --- |
| `hello_test` | Print a greeting with `println!`. |
| `test_variable` | Declare a variable with `let` and use `{}` to insert its value into a greeting. |
| `test_mutable` | Change a variable's value with `let mut`. |
| `static_typing` | Explore why a variable of type `&str` can't hold an integer. |
| `shadowing` | Reuse a name for a new variable with a different type. |

## How does `mut` differ from shadowing?

Run these two exercises separately and compare the second greeting in each.

```sh
cargo test test_mutable -- --nocapture
cargo test shadowing -- --nocapture
```

In `test_mutable`, the value of `name` changes from `"violet evergarden"` to `"itachi uchiha"`. The `mut` keyword allows reassignment. Both values have the same type, `&str`.

In `shadowing`, the line `let name = 10;` creates a new variable that hides the previous one. The second greeting prints `hello 10` because the new variable holds an integer.
