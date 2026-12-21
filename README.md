# Learning Rust 🦀

I'm learning Rust through small examples I can run one at a time. I started with `Hello, world!` and then explored how Rust handles variables, types, and changes to a value.

My latest exercises explore borrowed string slices (`&str`) and owned strings (`String`). All exercises are in [src/main.rs](src/main.rs). This project uses Rust 2024 and has no external dependencies.

## Getting started

With Rust, Cargo, and Git installed, clone the repository and run the main program.

```sh
git clone https://github.com/diditeko/rust-learning.git
cd rust-learning
cargo run
```

The main program prints `Hello, world!`. Each exercise is a separate `#[test]` function. Run the full set and see what each function prints with this command.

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
| `explicit`, `number` | Specify types such as `i32` and `f64`. |
| `number_conversion`, `number_op` | Cast numbers with `as`, multiply integers, and divide floating-point values. |
| `augmentend_assignment` | Update a value with `+=`. |
| `boolean`, `comparison_operator`, `op_boolean` | Combine attendance and grade checks with `&&`. |
| `char` | Write character literals using single quotes. |
| `tuple`, `mutable_tuple` | Destructure a tuple and update individual fields. |
| `test_unit` | Inspect the unit value `()` returned by a function. |
| `array`, `array_mutable`, `dimensional_array` | Read and update elements, check array length, and index a 2×2 matrix. |
| `constant` | Define constants at module and function level. |
| `variable_scope` | Trace which variables are visible inside and outside a nested block. |
| `stack_heap` | Follow two function calls to see when each local `String` releases its heap buffer. |
| `string` | Trim a string slice and reassign a variable to point to different text. |
| `string_type` | Compare how `push_str` and `replace` affect an owned string. |

## What changes when I edit a string?

```sh
cargo test string -- --nocapture --test-threads=1
```

In `string`, `trim()` returns a slice that skips the surrounding spaces. The original text keeps its spaces. A `&str` holds a pointer and a byte length. It can refer to a string literal in the program or to part of a heap-allocated `String`. Reassigning `username` changes which text it refers to.

In `string_type`, `push_str()` appends text to `name`. The first call to `replace()` triggers a compiler warning because the exercise discards the new string. The next line prints the unchanged `name`. The second call saves the result in `name2`, so the final line prints the replacement.

## Memory management in Rust

```sh
cargo test stack_heap -- --nocapture
```

The exercise prints `10, messi` followed by `20, ronaldo`. Each function has its own stack frame. In the usual stack model, the local integer and the `String` metadata (pointer, length, and capacity) live in that frame. The text itself lives in a buffer on the heap.

When `function_a` returns, Rust drops its local `String` and frees the buffer for `"messi"` before `function_b` starts. Rust uses ownership to manage this memory without a garbage collector.

## What happens when a block ends?

```sh
cargo test variable_scope -- --nocapture
```

The inner block can read both `a` and `b`. After the closing brace, only `a` is still in scope. Uncomment the last `println!` in `variable_scope` and run the command again to see compiler error `E0425`. Comment it out again to run the tests.

## How does `mut` differ from shadowing?

Run these two exercises separately and compare the second greeting in each.

```sh
cargo test test_mutable -- --nocapture
cargo test shadowing -- --nocapture
```

In `test_mutable`, the value of `name` changes from `"violet evergarden"` to `"itachi uchiha"`. The `mut` keyword allows reassignment. Both values have the same type, `&str`.

In `shadowing`, the line `let name = 10;` creates a new variable that hides the previous one. The second greeting prints `hello 10` because the new variable holds an integer.
