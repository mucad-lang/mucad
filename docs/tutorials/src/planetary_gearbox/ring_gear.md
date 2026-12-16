# Construct a fitting ring gear

The ring gear touches the planet gears. Its number of teeth depends on the `SUN` and `PLANET`
constants: `teeth = SUN + 2 * PLANET`. The ring gear has to be rotated by an angle called
`clock_angle`: `(180° + 2 * angle * (SUN + PLANET)) / teeth;`.

We can then construct a gear profile using `teeth` and `clock_angle`.
In the next step, we subtract the gear from a [`Circle`](std::geo2d::Circle).
The circle has a diameter `d = MODULE * teeth + border` and `border = 16mm`.

```mu,ring_gear
const SUN    = 90;
const PLANET = 26;
const MODULE = 1mm;

use std::geo2d::InvoluteGearProfile;

/// A construction of a ring around planet gears and sun gear.
part RingGear(angle: Angle) {
    teeth       = SUN + 2 * PLANET;
    clock_angle = (180° + 2 * angle * (SUN + PLANET)) / teeth;
    gear        = InvoluteGearProfile(module = MODULE, teeth).rotate(clock_angle);
    border      = 16mm;

    #[color = "green"]
    (Circle(d = MODULE * teeth + border) - gear).extrude(20mm);
}

angle = 0°;
RingGear(angle);
```

Let's assemble the sun gear, planet gears and ring gear into a gear box in the final step.
