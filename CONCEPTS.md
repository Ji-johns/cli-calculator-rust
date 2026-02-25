# Rust Concepts Quick Reference

## Quick Concept Map

| Concept | Example | Purpose |
|---------|---------|---------|
| **Variables** | `let x = 5;` | Store immutable data |
| **Type Annotation** | `let x: i32 = 5;` | Explicitly specify type |
| **References** | `&value` | Borrow without ownership |
| **Match** | `match result { Ok(v) => v, Err(e) => ... }` | Pattern matching |
| **Result** | `Result<T, E>` | Handle success/error |
| **Option** | `Option<T>` | Handle presence/absence |
| **Macros** | `println!("text")` | Code generation |
| **Functions** | `fn name(param: Type) -> ReturnType` | Reusable code blocks |

## Common Patterns in Our Calculator

### 1. Parsing with Error Handling
```rust
let num: f64 = match args[1].parse() {
    Ok(n) => n,
    Err(_) => {
        eprintln!("Error message");
        process::exit(1);
    }
};
```

### 2. Returning Results
```rust
fn calculate(a: f64, op: &str, b: f64) -> Result<f64, String> {
    match op {
        "+" => Ok(a + b),
        _ => Err(String::from("Invalid operator"))
    }
}
```

### 3. Testing
```rust
#[test]
fn test_name() {
    assert_eq!(calculate(5.0, "+", 3.0).unwrap(), 8.0);
}
```

## Key Rust Principles

1. **Ownership**: Each value has one owner
2. **Borrowing**: Can reference data without owning it
3. **No Null**: Use `Option<T>` instead
4. **Explicit Errors**: Use `Result<T, E>` instead of exceptions
5. **Memory Safety**: Guaranteed at compile time
