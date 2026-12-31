# Learning Rust 🦀

I'm learning Rust through small exercises in [src/main.rs](src/main.rs). My latest exercises use shared and mutable references to read or update a `String` that the caller still owns. This project uses Rust 2024 and has no external dependencies.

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
| References and borrowing | Shared references with `&`, mutable references with `&mut`, and rules for overlapping borrows |

## References and borrowing

A **reference** lets code access a value owned elsewhere. **Borrowing** is the act of taking a reference. In `test_reference`, the caller owns `first_name` and `last_name`. Passing `&first_name` and `&last_name` gives `full_name_reference` shared access to both strings. The function reads them and returns a new `String`. The caller can still print both originals afterward.

```mermaid
flowchart LR
    First["Caller owns first_name: Monster"]
    Last["Caller owns last_name: sigma"]
    Fn["full_name_reference"]
    Result["Caller owns name: Monster sigma"]
    Fn -->|"reads via &first_name"| First
    Fn -->|"reads via &last_name"| Last
    Fn -->|"returns a new String"| Result
```

A shared reference such as `&String` lets this function read the text. Calling `push_str()` through it fails even if the caller declared the original binding with `let mut`.

### Mutable references

In `test_change_value2`, the caller declares `let mut value` and passes `&mut value` to `change_value2`. The function appends `" Test"` to the caller's existing string. The caller then borrows it again through `valueborrowing1` and calls the same function.

```mermaid
sequenceDiagram
    participant Caller
    participant Fn as change_value2
    Note over Caller: Owns value = didit
    Caller->>Fn: Pass &mut value
    Note over Fn: Append Test to the caller's String
    Fn-->>Caller: Return
    Note over Caller: Print didit Test
    Caller->>Fn: Pass valueborrowing1
    Note over Fn: Append Test again
    Fn-->>Caller: Return
    Note over Caller: Print didit Test Test
```

For the same value, Rust allows multiple overlapping shared borrows or one active mutable borrow. A mutable borrow cannot overlap another borrow of that same value. In this exercise, the second borrow works because the first has already ended. Uncommenting both `valueborrowing2` lines would create two overlapping mutable borrows, since `valueborrowing1` is still used afterward.

```sh
cargo test --locked test_reference -- --nocapture
cargo test --locked test_change_value2 -- --nocapture
```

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
