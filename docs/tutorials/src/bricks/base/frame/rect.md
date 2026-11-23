# Creating a rectangle

To construct a rectangle in µcad, we use a sketch with the name `Rect`.

Open the [playground](https://play.mucad.org) and enter the following code:

```mu,rect
Rect(width = 31.8mm, height = 15.8mm);
```

The above statement constructs a *sketch* `Rect`
with the parameters `width` and `height` and its values `31.8mm` and `15.8mm`, respectively.

All values are attached to a unit (like `mm` in the above code).
Units are a core syntax feature of µcad.
A unit implicitly defines the type (e.g. using `mm` will lead to a `Length` type).

In µcad, statements end with a semicolon (`;`).
Executing this statement will eventually construct the rectangle.
