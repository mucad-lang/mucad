# Source Files

A source file is a module, whose name is the name of the file with the extension `.mu`.
Each µcad program has at least one main source file with a [Start Code](../eval/start_code.md).

A source file can contain start code, which is only evaluated when the source file is executed
directly:

```mu,start_code
// A definition, which is evaluated only when it is used.
sketch Shape(size: Length) {
    Circle(r = size);
}

// The start code, which is evaluated when the file is executed.
size = 50mm;
Shape(size);
```
