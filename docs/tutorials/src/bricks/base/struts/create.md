# Creating circles

We now can easily construct a single strut by using `Circle()` and repeat the lesson we had before.

```mu,circle
Circle(diameter = 6.51mm) - Circle(diameter = 4.8mm);
```

We can also abbreviate `diameter` by simply writing `d`.
Moreover, we can improve it slightly by storing the expression `Circle(d = 6.51mm) - Circle(d = 4.8mm)` in a value, say `strut`.

```mu,circle
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);
```

However, but our brick needs *three* struts.

The shape of each strut remains the same - they’re simply offset horizontally by `8mm` to left and right.

From the concept we know already, a first solution could be to write the strut three times
and translate them using [`translate`](mu://std::geo2d::translate).

```mu,multiple
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);

strut;
strut.translate(x = 8mm);
strut.translate(x = -8mm);
```

The code above produces the expected result. However, the code is quite repetitive, because we need to write out each `translate(...)` call manually.

And more importantly:
What if we wanted the number of struts to be flexible or generated dynamically?

To solve this in a clean and scalable way, µcad supports *list expansion*, allowing us to generate repeated geometry with minimal, reusable code.

Let’s explore that next.
