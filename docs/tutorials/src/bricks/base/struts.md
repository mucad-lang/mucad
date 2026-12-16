# Creating the struts

Now that we have finished the frame, we can start with the struts.

We find three inner and three outer circles with the diameters of `4.8mm` and `6.51mm`. Quite
similar to the rectangles we have used in `Frame`, but now there are three times more elements.

## Creating circles

We can now easily construct a single strut by using [`Circle`](std::geo2d::Circle) and applying the
lesson we learned before.

```mu,circle
Circle(diameter = 6.51mm) - Circle(diameter = 4.8mm);
```

We can also abbreviate `diameter` by simply writing `d`. Moreover, we can improve it slightly by
storing the expression `Circle(d = 6.51mm) - Circle(d = 4.8mm)` in a value, say `strut`.

```mu,circle_named
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);
```

However, our brick needs *three* struts.

The shape of each strut remains the same - they’re simply offset horizontally by `8mm` to the
left and right.

With the concepts we already know, a first solution could be to write the strut three times
and translate them using [`translate`](std::ops::translate).

```mu,multiple
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);

strut;
strut.translate(x = 8mm);
strut.translate(x = -8mm);
```

The code above produces the expected result. However, the code is quite repetitive, because we need
to write out each `translate(...)` call manually.

And more importantly:
What if we wanted the number of struts to be flexible or generated dynamically?

To solve this in a clean and scalable way, µcad supports *list expansion*, allowing us to generate
repeated geometry with minimal, reusable code.

## List expansion

To avoid having to call `translate` multiple times, µcad provides a powerful feature called *list
expansion*.

Instead of applying `translate(...)` separately for each position, you can pass it a
[list of values](mu://ref/lists). An array of values is expressed with `[]` brackets. µcad will then
automatically apply the operation once for each value in the list.

This allows us to shorten the previous example significantly:

```mu,list_expansion
strut = Circle(d = 6.51mm) - Circle(d = 4.8mm);

strut.translate(x = [-8mm, 0mm, 8mm]);
```

With just a single line of code, we've created three struts – each correctly positioned!

This approach is not only more concise, but also easier to maintain and scale,
especially if you later want to add more positions dynamically.

## Finish the struts

Maybe you are already asking yourself whether there is something similar to `std::geo2d::Frame`
for our circles?

Yes, there is, and it's called [`std::geo2d::Ring`](std::geo2d::Ring).
So let's rewrite our strut code once more:

```mu,ring
use std::geo2d::Ring;

Ring(outer_diameter = 6.51mm, inner_diameter = 4.8mm).translate(x = [-1..1] * 8mm);
```

At this point, we are almost finished with the base; we just need to combine the frame and the
struts.
