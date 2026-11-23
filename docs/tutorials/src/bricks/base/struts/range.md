# Ranges

In the previous example, we still have to write `8mm` twice, but we can change this be multiplying the array with that value:

```mu,array_mul
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);

strut.translate(x = [-1, 0, 1] * 8mm);
```

The term `[-1, 0, 1]` can be replaced with a range expression `[-1..1]`, which yields the list we need:

```mu,ranges
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);

strut.translate(x = [-1..1] * 8mm);
```

A range expression has the syntax `[m..n]` where `m` and `n` have to be of type `Integer`.

As you might have mentioned µcad ranges differ from ranges in other languages (like Rust):
They include the end value - in Rust you would have to write `[-1..=1]` to achieve the same
if you write `[-1..1]` in µcad.
