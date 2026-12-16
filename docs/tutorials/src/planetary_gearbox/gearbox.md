# A parametric planetary gear box

The final step is to put the three different gears together:

1) `part SunGear()`.
2) `part PlanetGear(angle: Angle)`.
3) `part RingGear(angle: Angle)`.

Therefore, we create a `part PlanetaryGearBox(angle = 0°)`.
As an additional trick, we can prevent constructing an invalid kinematic by using [`assert_eq`](`std::assert_eq`).

```mu,gearbox
const SUN    = 90;
const PLANET = 26;
const MODULE = 1mm;

use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

part SunGear() {
    #[color = "yellow"]
    Gear(SUN);
}

op planet_at(angle: Angle) {
    x    = MODULE * (SUN + PLANET) / 2;   // Formula for translation
    spin = (180° + angle * SUN) / PLANET; // Format to spin the gear
    @input
        .rotate(spin)
        .translate(x)
        .rotate(angle);
}

part PlanetGear(angle: Angle) {
    #[color = "blue"]
    Gear(PLANET).planet_at(angle);
}

/// A construction of a ring around planet gears and sun gear.
part RingGear(angle: Angle) {
    prop teeth = SUN + 2 * PLANET;
    ring_angle = (180° + 2 * angle * (SUN + PLANET)) / teeth;
    gear       = InvoluteGearProfile(module = MODULE, teeth).rotate(ring_angle);
    #[color = "green"]
    (Circle(d = MODULE * teeth + 16mm) - gear).extrude(20mm);
}

part PlanetaryGearBox(angle = 0°) {
    const PLANETS      = 8;
    prop planet_angles = [1..PLANETS] / PLANETS * 360° + angle;

    // This assures we always have a working kinematic.
    ring_teeth_ratio = std::math::fract(2 * (SUN + PLANET) / PLANETS);
    assert_eq(ring_teeth_ratio, 0.0);

    SunGear();
    PlanetGear(planet_angles);
    RingGear(angle);
}

PlanetaryGearBox(0°);
```

We now have constructed a planetary gear box with a working kinematic.
Press the `Edit` button and change the `angle` parameter of the gear box.
