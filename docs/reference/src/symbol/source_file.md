# Source Files

A source file is a module, whose name is the name of the file with the extension `.mu`.
Each µcad program has at least a main source file with a [Start Code](../eval/start_code.md).

A source file can contain a start code:

```mu
sketch Shape(size: Length) {
  Circle(r = size);
}

Shape(50mm); // Drawing code.
```

<!-- TODO: Example of a start code, separating it from a sketch definition -->

that can only be evaluated directly when the source code is executed
