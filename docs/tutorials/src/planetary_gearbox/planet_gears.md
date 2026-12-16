# Planet gears

Now we want to construct the planet gears.
Similar to the `part SunGear`, we implement a `part PlanetGear`.

```mu,planet_gear
const PLANET = 26;
const SUN    = 90;
const MODULE = 1mm;

use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

part SunGear() {
    #[color = "yellow"]
    Gear(SUN);
}

part PlanetGear() {
    #[color = "blue"]
    Gear(PLANET);
}

SunGear();
PlanetGear().translate(x = 100mm).rotate(90°);
```

For the kinematics, we need to make sure that the planet gears and the sun gear are attached correctly.

The sun gear is static but the planet gears *revolve* around the sun gear at a certain angle.
We implement an operation called `planet_at` that positions and spins the planet gears correctly.

```mu,planet_gears
const PLANET = 26;
const SUN    = 90;
const MODULE = 1mm;

/// Operation to calculate the spin and position of a planet gear.
op planet_at(angle: Angle) {
    spin = (180° + angle * SUN) / PLANET; // Formula to spin the gear
    x    = MODULE * (SUN + PLANET) / 2;   // Formula for translation
    @input
        .rotate(spin)
        .translate(x)
        .rotate(angle);
}

part PlanetGear(angle: Angle) {
    #[color = "blue"]
    Gear(PLANET).planet_at(angle);
}

const PLANETS = 8;

use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

part SunGear() {
    #[color = "yellow"]
    Gear(SUN);
}

angle = 0°;

SunGear();
PlanetGear([1..PLANETS] / PLANETS * 360° + angle);
```

You can click the `Edit` button on the example above and play with the `angle` variable to see how
the kinematics of the planet gears work.
