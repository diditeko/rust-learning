# Learning Rust 🦀

I'm learning Rust through small examples I can run one at a time. I started with `Hello, world!` and then explored how Rust handles variables, types, and changes to a value.

My latest exercises explore recursion by printing a message repeatedly and computing a factorial. All exercises are in [src/main.rs](src/main.rs). This project uses Rust 2024 and has no external dependencies.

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
| `ownership_rules` | Follow two local values through nested scopes. |
| `data_copy` | Copy an integer and use both variables afterward. |
| `ownership_movement` | Move a `String` to a new variable by assignment. |
| `clone` | Create an independent copy of an owned `String` with `.clone()`. |
| `if_expression` | Assign the value of an `if` expression to a variable. |
| `sentiment_analysis` | Validate a score and map it to one of five sentiment labels. |
| `loop_expression` | Use `continue` to skip even numbers and `break` to stop the loop. |
| `loop_return_value` | Use `break` with a value and assign the result of the loop. |
| `loop_label` | Exit an outer loop by label while printing a multiplication table. |
| `while_loop` | Use a condition to print even numbers from 0 through 10. |
| `array_itteration` | Step through an array with a `while` loop and an index. |
| `array_itteration_forloop` | Visit each array element directly with `for`. |
| `range` | Use `0..5` to visit array indices 0 through 4. |
| `test_hello` | Call a function with no arguments. |
| `test_name` | Pass two `&str` arguments to a function. |
| `test_factorial` | Return a value from a function that multiplies integers in an inclusive range. |
| `test_print_text` | Print a message recursively until the counter reaches zero. |
| `test_factorial_recrusive` | Compute a factorial recursively, using `1` as the result for inputs of 0 or 1. |

## Recursive functions

A recursive function calls itself with an input that gets closer to its stopping condition. In `print_text`, each call prints the message and passes `times - 1` to the next call. At zero, the function returns immediately. The factorial exercise multiplies `n` by the result for `n - 1` and stops at `n <= 1`, so `5!` evaluates to `120`.

```sh
cargo test test_print_text -- --nocapture
cargo test test_factorial_recrusive -- --nocapture
```

## Ranges and function return values

The range `0..5` excludes its end, so it yields the five indices of the array. The inclusive range `1..=n` includes `n`, so `factorial_loop(5)` multiplies 1 through 5 and returns `120`. The final expression `result` supplies the return value. The exercise uses an early `return 0` for inputs below 1.

```sh
cargo test range -- --nocapture
cargo test test_factorial -- --nocapture
```

## Iterating over an array with `for`

Both array exercises print the elements from `A` through `E` in order. The `while` exercise checks the array length and increments an index. In the `for` exercise, `for i in array` gives the loop body the next element on each iteration.

```sh
cargo test array_itteration_forloop -- --nocapture
```

## Returning a value from `if`

Each branch of an `if` expression can return a value. In `if_expression`, the branches return labels of the same type, `&str`. With an input of `9`, the exercise prints `result: good`.

`sentiment_analysis` checks the inclusive range `0.0..=1.0` first, then checks thresholds from highest to lowest. Its example score of `0.85` prints `Sentiment: Very Positive`.

```sh
cargo test if_expression -- --nocapture
cargo test sentiment_analysis -- --nocapture
```

## Stack, heap, and ownership

![Before and after a String move. The stack metadata moves from name1 to name2 and points to the same heap buffer.](docs/stack-heap-ownership.svg)

In `ownership_movement`, `let name2 = name1;` transfers ownership of the `String`. Both panels show the same heap buffer. Rust considers `name1` moved, and `name2` now owns the buffer.

In `data_copy`, `let b = a;` copies the integer because its type implements `Copy`. Both variables are still usable, and the exercise prints `10 10`. Copy behavior depends on the type. A fixed-size `String` value still manages a heap allocation and does not implement `Copy`.

```sh
cargo test ownership -- --nocapture
cargo test data_copy -- --nocapture
```

## What changes when I edit a string?

```sh
cargo test string -- --nocapture --test-threads=1
```

In `string`, `trim()` returns a slice that skips the surrounding spaces. The original text keeps its spaces. A `&str` holds a pointer and a byte length. It can refer to a string literal in the program or to part of a heap-allocated `String`. Reassigning `username` changes which text it refers to.

In `string_type`, `push_str()` appends text to `name`. The exercise then saves the new string returned by `replace()` in `name2` and prints it. The original `name` keeps its text after the append.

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
