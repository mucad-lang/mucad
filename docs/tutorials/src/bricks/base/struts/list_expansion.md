# List expansion

To avoid having to call `translate` multiple times, µcad provides a powerful feature called *list expansion*.

Instead of applying `translate()` separately for each position, you can pass it a [list of values](mu://ref/lists).
An array of values is expressed with `[]` brackets.
µcad then will automatically apply the operation once for each value in the list.

This allows us to shorten the previous example significantly:

```mu,list_expansion
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);

strut.translate(x = [-8mm, 0mm, 8mm]);
```

With just a single line of code, we've created three struts – each correctly positioned!

This approach is not only more concise, but also easier to maintain and scale,
especially if you later want to add more positions dynamically.
