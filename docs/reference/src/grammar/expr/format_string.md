# Format Strings

A string is text in double quotes, which can contain expressions in curly braces.

<!-- TODO: Write this section. -->

**To cover:**

- String literals and escape sequences, e.g. `\"`, `\\`, `\n`
- Expressions in `{…}`, which are formatted into the string
- Format specifications `{expr:0width.precision}`
- Literal braces `{{` and `}}`
- Concatenation with `+`, e.g. of long strings

## Format strings

```mu,format_string?mode=compile
radius = 5mm;
std::print("radius = {radius}");
std::print("pi = {3.14159:06.2}");
std::print("a \"quoted\" word");
```
