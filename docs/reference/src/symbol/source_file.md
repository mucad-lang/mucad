# Source Files

A source file is a module, whose name is the name of the file with the extension `.mu`.
Each µcad program has at least one main source file with a [Start Code](../eval/start_code.md).

A source file can contain start code, which is only evaluated when the source file is executed
directly:

```mu
sketch Shape(size: Length) {
    Circle(r = size);
}

Shape(50mm); // Drawing code.
```

<!-- TODO: Example of a start code, separating it from a sketch definition -->
