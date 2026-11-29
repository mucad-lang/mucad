# Functions

Calling a function matches the arguments, runs the body and returns the result.

```mu,function
fn dist(a: Length, b: Length) -> Length {
    a - b;
}

// Call the function with positional arguments.
assert_eq(dist(3mm, 2mm), 1mm);

// Calling with function wuth named arguments
assert_eq(dist(b = 3mm, a = 2mm), -1mm);

// List expansion when calling a function
assert_eq(dist([3mm, 2mm], 1mm), [2, 1]mm);
```

Functions are *strictly-scoped*, which means you cannot only pass local values from outside.

```mu
a = 3mm;

fn f(b: Length) {
    a // error: local `a` is not accessible here
}

f(a); // ok: You can call `f` with `a` as an argument. 
```
