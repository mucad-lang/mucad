const SUN    = 90;
const PLANET = 26;
const MODULE = 1mm;

use std::geo2d::InvoluteGearProfile;

sketch Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth);
}

sketch SunGear() {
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

sketch PlanetGear(angle: Angle) {
    #[color = "blue"]
    Gear(PLANET).planet_at(angle);
}

/// A construction of a ring around planet gears and sun gear.
sketch RingGear(angle = 0°) {
    prop teeth = SUN + 2 * PLANET;
    ring_angle = (180° + 2 * angle * (SUN + PLANET)) / teeth;
    gear       = InvoluteGearProfile(module = MODULE, teeth).rotate(ring_angle);
    #[color = "green"]
    Circle(d = MODULE * teeth + 16mm) - gear;
}

const PLANETS      = 8;

SunGear();
PlanetGear([1..PLANETS] / PLANETS * 360°);
RingGear();
