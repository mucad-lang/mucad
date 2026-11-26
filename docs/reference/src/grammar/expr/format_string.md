# Format Strings

A *format string* is text in double quotes `"`, which can contain expressions in curly braces `{}`.

```mu,format_string
radius = 5mm;
print("radius = {radius}");
print("pi = {3.14159:06.2}");
print("a \"quoted\" word");
```

Anything inside a `{…}` is a considered as an expression. The expression inside a format string must
be `bodyless`, this means it must itself not contain any `{}` braces. Moreover, the expression can
have an optional format specification: `{expr:0width.precision}`.

<!--TODO: Add example -->

String literals and escape sequences can be escaped `\"`, `\\`, `\n`.
Literal braces can be expressed with `{{` and `}}`.

<!--TODO: Add example -->

Format string can be concatenated with `+`:

```mu,format_string_concatenation
foo = "A" + "B" + "C";
bar = 42mm;
print("FOO = {foo}" + "BAR = {bar}");
```
