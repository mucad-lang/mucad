// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! A planetary gearbox: a sun gear in the middle drives four planet gears, which roll in the
//! internal teeth of a ring gear and turn their carrier. With a fixed ring, the carrier turns
//! `1 + RING / SUN` = 4.2 times slower than the sun.
//!
//! The planets run on needle bearings on the pins of the carrier. The ring gear sits in a
//! housing, which is open at the front to show the gears.
//!
//! The teeth must satisfy:
//! * `RING = SUN + 2 * PLANET`, so that the planets touch the sun and the ring.
//! * `(SUN + RING) / PLANETS` is an integer, so that the planets are evenly spaced.
//! * `PLANET` is even, so that a planet faces the ring with a gap like it faces the sun.

use std::geo2d::*;
use std::geo3d::*;
use std::ops::*;

/// The module of all gears.
const MODULE = 2mm;

/// The teeth of the sun gear.
const SUN = 20;

/// The teeth of each planet gear.
const PLANET = 22;

/// The internal teeth of the ring gear: `SUN + 2 * PLANET`.
const RING = 64;

/// The number of planets.
const PLANETS = 4;

/// The play between the teeth.
const BACKLASH = 0.2mm;

/// The width of the teeth along the axis.
const WIDTH = 20mm;

/// The depth of the housing behind the gears.
const DEPTH = 20mm;

/// The outer radius of the housing.
const HOUSING_RADIUS = 80mm;

/// The outer radius of the ring gear inside the housing.
const RING_RADIUS = 72mm;

/// The radius of the bores of the planets.
const BORE = 13mm;

/// The radius of the pins of the carrier.
const PIN = 9.5mm;

/// The number of needles of each bearing.
const NEEDLES = 18;

/// The distance between the sun and a planet.
fn center() -> Length {
    return MODULE * (SUN + PLANET) / 2;
}

/// Move a part of a planet from the x axis to its angle around the sun.
op planet_at(angle: Angle) {
    @input.translate(x = center()).rotate(angle);
}

/// A planet gear at an angle around the sun.
///
/// It is rotated like it rolled there from the x axis around the fixed sun, where a gap faces
/// the tooth of the sun on the x axis.
part PlanetGear(angle: Angle) {
    (InvoluteGearProfile(module = MODULE, teeth = PLANET, backlash = BACKLASH) - Circle(r = BORE))
        .extrude(WIDTH)
        .rotate(180° + 180° / PLANET + angle * SUN / PLANET)
        .planet_at(angle);
}

/// The needles of the bearing of a planet, between its bore and its pin.
part Needles(angle: Angle) {
    Circle(d = 3.3mm)
        .polar_array(NEEDLES, (BORE + PIN) / 2)
        .extrude(WIDTH - 2mm)
        .translate(z = 1mm)
        .planet_at(angle);
}

/// A pin of the carrier, on which a planet turns.
part Pin(angle: Angle) {
    Circle(r = PIN)
        .extrude(WIDTH + 8mm)
        .translate(z = -8mm)
        .planet_at(angle);
}

/// The planet carrier behind the planets, which holds their pins.
part Carrier() {
    (Circle(r = center() + 14mm) - Circle(r = 12mm)).extrude(6mm).translate(z = -8mm);
}

/// The sun gear.
part SunGear() {
    InvoluteGearProfile(module = MODULE, teeth = SUN, backlash = BACKLASH).extrude(WIDTH);
}

/// The input shaft of the sun gear, with a bore at its front.
part Shaft() {
    (
        Circle(r = 11mm).extrude(WIDTH + 30mm)
            - Circle(r = 2.5mm).extrude(10mm).translate(z = WIDTH + 21mm)
    ).translate(z = -10mm);
}

/// The ring gear, whose internal teeth are cut by an external gear with the backlash as
/// negative backlash, and rotated by half a tooth, so that a tooth faces the gap of a planet
/// on the x axis.
part RingGear() {
    cutter = InvoluteGearProfile(
        module    = MODULE,
        teeth     = RING,
        backlash  = -BACKLASH,
        clearance = 0mm,
    ).rotate(180° / RING);
    (Circle(r = RING_RADIUS) - cutter).extrude(WIDTH + 12mm).translate(z = -10mm);
}

/// The housing around the ring gear, with three radial holes with counterbores.
part Housing() {
    hole = Circle(d = 9mm).extrude(20mm).translate(z = RING_RADIUS - 2mm)
        | Circle(d = 15mm).extrude(5mm).translate(z = HOUSING_RADIUS - 3mm);

    {
        Ring(outer_radius = HOUSING_RADIUS, inner_radius = RING_RADIUS).extrude(WIDTH + DEPTH);
        Circle(r = HOUSING_RADIUS).extrude(6mm).translate(z = -6mm);
    }.union().translate(z = -DEPTH)
        - hole
            .rotate(y = 90°)
            .translate(z = WIDTH / 2)
            .rotate([30°, 150°, 270°]);
}

/// The bright rim at the front of the housing.
part Rim() {
    Ring(outer_radius = HOUSING_RADIUS, inner_radius = RING_RADIUS - 2mm)
        .extrude(3mm)
        .translate(z = WIDTH + 2mm);
}

std::assert_eq(RING, SUN + 2 * PLANET);

// The angles of the planets around the sun.
planets = [1..PLANETS] / PLANETS * 360°;

// The parts of a color are united, so that the color applies to all of them.
#[color = "#9A9CA0"]
{
    SunGear();
    PlanetGear(planets);
    RingGear();
}.union();

#[color = "#E4E4E4"]
{
    Needles(planets);
    Rim();
}.union();

#[color = "#C8C8CA"]
{
    Pin(planets);
}.union();

#[color = "#55575A"]
Shaft();

#[color = "#6E7074"]
Carrier();

#[color = "#2A2A2C"]
Housing();
