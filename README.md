# Learning Rust 🦀

I'm learning Rust through small exercises in [src/main.rs](src/main.rs). My latest exercise shows why a function returns an owned `String` when it creates new text. This project uses Rust 2024 and has no external dependencies.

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
| References and borrowing | Shared and mutable references, overlapping borrows, and dangling references |

## References and borrowing

A **reference** lets code access a value owned elsewhere. **Borrowing** is the act of taking a reference. In `test_reference`, the caller owns `first_name` and `last_name`. Passing `&first_name` and `&last_name` gives `full_name_reference` shared access to both strings. The function reads them and returns a new `String`. The caller can still print both originals afterward.

![Shared and mutable references side by side. The caller owns each String while the function reads or updates it through a reference.](docs/shared-and-mutable-borrows.svg)

A shared reference such as `&String` lets this function read the text. Calling `push_str()` through it fails even if the caller declared the original binding with `let mut`.

### Mutable references

In `test_change_value2`, the caller declares `let mut value` and passes `&mut value` to `change_value2`. The function appends `" Test"` to the caller's existing string. The caller then borrows it again through `valueborrowing1` and calls the same function.

### Why do two mutable references fail?

![Borrow timelines comparing E0499 when r1 and r2 overlap with a valid example where r1 is used before r2 is created.](docs/mutable-borrow-overlap.svg)

Uncommenting both `valueborrowing2` lines triggers **E0499**. The diagram shortens the names to `r1` and `r2`. When Rust reaches the second `&mut value`, the first borrow is still active because `change_value2(r1)` comes later. Moving that call before the second borrow lets the first borrow end in time. Both references can be declared in the same block.

The same rule also prevents a mutable borrow from overlapping a shared borrow of that value. It gives the mutable reference exclusive access while it is active.

```sh
cargo test --locked test_reference -- --nocapture
cargo test --locked test_change_value2 -- --nocapture
```

### Returning a value created inside a function

In `test_dangling`, `get_fullname` borrows two input strings and uses `format!` to create a new local `String`. Returning `&name` would leave the caller with a reference to a local value that is dropped when the function returns, so Rust rejects it. Returning `name` as a `String` transfers ownership of the new text to the caller. The caller can still use both input strings.

```sh
cargo test --locked test_dangling -- --nocapture
```

## Stack, heap, and ownership

![A String moves from name1 to name2 while its heap buffer stays in place.](docs/stack-heap-ownership.svg)

A `String` owns a heap buffer. Moving it transfers ownership of that buffer, and the original binding can no longer be used. When the owner goes out of scope, the `String` is dropped and its buffer is freed.

An `i32` implements `Copy`, so both bindings remain usable after assignment. Calling `.clone()` on a `String` creates a separate owned string. Copy behavior depends on the type.

## Ownership across function calls

- `test_hi` passes an `i32` by value and can still use the original number. Passing a `String` by value moves it into `hi`.
- `test_fullname` moves two strings into `full_name`. The function creates and returns a new joined string, which the caller owns.
- `test_fullnames` moves in two strings and returns both originals alongside the joined string. The caller can use all three after unpacking the tuple.

![The caller moves two Strings into full_names and receives both originals plus the joined String in a tuple.](docs/ownership-across-function-calls.svg)

```sh
cargo test test_hi -- --nocapture
cargo test test_fullname -- --nocapture
```
