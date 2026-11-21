# Quantities

A quantity is a number with a physical type, e.g. a length or an angle, which is written with a unit.

<!-- TODO: Write this section. -->

**To cover:**

- Why quantities: units are checked, values are converted to base units
- Fixed point numbers and their precision
- Units of a quantity and their conversion, e.g. `1in` is `25.4mm`
- Scalars without a unit and percentages

<!-- mucad:units() -->

## Quantities

```mu,quantities?mode=compile
width = 1in;        // 25.4mm
angle = 0.5turns;   // 180°
ratio = 25%;        // 0.25
```

## Units

Quantities are equal, if their values in the base unit are equal.

```mu,unit_conversion?mode=compile
std::assert_eq(6cm - 2cm, 0.04m);
std::assert_eq(1in, 25.4mm);
std::assert_eq(0.1m, 100mm);
std::assert_eq(1ml, 1cm3);
std::assert_eq(1000µm, 1mm);
std::assert_eq(1000µl, 1ml);
std::assert_eq(1000000µm2, 1mm2);
std::assert_eq(1000000000µm³, 1mm³);
```
