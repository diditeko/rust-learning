# Learning Rust 🦀

I'm learning Rust through small exercises in [src/main.rs](src/main.rs). My latest exercises follow ownership as values move into and out of functions. This project uses Rust 2024 and has no external dependencies.

## Run the exercises

```sh
git clone https://github.com/diditeko/rust-learning.git
cd rust-learning
cargo test -- --show-output
```

Most exercises demonstrate behavior by printing values. Read the output to see what each example does.

## What I've covered

| Topic | Key concepts |
| --- | --- |
| Variables and data | Mutability, shadowing, scope, scalar types, tuples, arrays, and strings |
| Control flow | `if` expressions, loops, `break`, `continue`, and inclusive and exclusive ranges |
| Functions | Parameters, return values, and recursion with a base case |
| Memory and ownership | Stack and heap, move, `Copy`, `clone()`, and passing or returning owned values |

## Stack, heap, and ownership

![A String moves from name1 to name2 while its heap buffer stays in place.](docs/stack-heap-ownership.svg)

A `String` owns a heap buffer. Moving it transfers ownership of that buffer, and the original binding can no longer be used. When the owner goes out of scope, the `String` is dropped and its buffer is freed.

An `i32` implements `Copy`, so both bindings remain usable after assignment. Calling `.clone()` on a `String` creates a separate owned string. Copy behavior depends on the type.

## Ownership across function calls

- `test_hi` passes an `i32` by value and can still use the original number. Passing a `String` by value moves it into `hi`.
- `test_fullname` moves two strings into `full_name`. The function creates and returns a new joined string, which the caller owns.
- `test_fullnames` moves in two strings and returns both originals alongside the joined string. The caller can use all three after unpacking the tuple.

```mermaid
sequenceDiagram
    participant Caller
    participant Fn as full_names
    Caller->>Fn: Move first_name and last_name in
    Note over Fn: Create the joined String
    Fn-->>Caller: Return (first_name, last_name, joined name)
    Note over Caller: Unpack the tuple into three bindings
```

```sh
cargo test test_hi -- --nocapture
cargo test test_fullname -- --nocapture
```
