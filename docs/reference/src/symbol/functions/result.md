# Function Results

A function returns its result with `return` or as the tail expression of its body.

```mu,function_results
fn sign(x: Scalar) -> Scalar {
    if x < 0 {
        return -1; // Early return.
    }
    1
}

s = sign(-2.0);
```

<!-- TODO -->

The function can return a result via:
* The `return` keyword: `fn f(a: Integer) -> Integer { return a; }`.
* The tail expression: `fn f(a: Integer) -> Integer { a }`.
  Using the tail expression is preferred.

Functions must have a result type. Functions without a result type (e.g. `std::print`) are *built-in* and *impure*.
