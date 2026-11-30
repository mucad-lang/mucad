# Quantities

A *quantity* is a number with a physical type, e.g. a length or an angle, which is written with a
unit.


```mu,quantities
width = 1in;      // 25.4mm
angle = 0.5turns; // 180°
ratio = 25%;      // 0.25
```

<!-- TODO -->

Each quantity has a base unit (e.g. `Length`, `Angle` as type).
*Scalars* are quantities without a unit.

During compilation, a unit of a quantity will be converted to its base unit, e.g. `1in` is `25.4mm`
Internally, quantities are represented as 128-bit fixed-point values.

## Units

Quantities are equal, if their values in the base unit are equal.

```mu,unit_conversion
assert_eq(6cm - 2cm,  0.04m);
assert_eq(1in,        25.4mm);
assert_eq(0.1m,       100mm);
assert_eq(1ml,        1cm3);
assert_eq(1000µm,     1mm);
assert_eq(1000µl,     1ml);
assert_eq(1000000µm2, 1mm2);
assert_eq(1000000000µm³, 1mm³);
```
