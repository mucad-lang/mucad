# Format Strings

A *format string* is text in double quotes `"`, which can contain expressions in curly braces `{}`.

```mu,format_string
radius = 5mm;
print("radius = {radius}");
print("pi = {3.14159:06.2}");
print("a \"quoted\" word");
```

Anything inside `{…}` is considered an expression. The expression inside a format string must
be `bodyless`, which means it must not contain any `{}` braces. Moreover, the expression can
have an optional format specification: `{expr:0width.precision}`.

```mu,format_specification
print("{1.5:06.2}"); // A width of 6 with 2 decimal places.
```

Special characters in string literals can be escaped: `\"`, `\\`, `\n`.
Literal braces can be expressed with `{{` and `}}`.

```mu,format_string_escapes
print("A \"quote\", a backslash \\ and {{braces}}");
```

Format strings can be concatenated with `+`:

```mu,format_string_concatenation
foo = "A" + "B" + "C";
bar = 42mm;
print("FOO = {foo}" + "BAR = {bar}");
```
