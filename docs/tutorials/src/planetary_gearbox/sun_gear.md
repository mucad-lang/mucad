# Sun gear

Let's start by constructing the profile of a gear. For this purpose, we use the
[`InvoluteGearProfile`](std::geo2d::InvoluteGearProfile) sketch of the µcad standard library.

```mu,gear_profile
const MODULE = 1mm;
std::geo2d::InvoluteGearProfile(90, MODULE);
```

The code snippet about constructs a gear with 90 teeth. `MODULE` is the *teeth size* of our gear.
The teeth size will be `1mm` for all gears we are constructing. Hence, we can define `MODULE = 1mm`
as a constant.

## A gear part

All of our gears are supposed to be a 3D parts and not just a 2D profile.
We implement a `part Gear` that forms a 3D gear by extrusion.

```mu,gear_part
const MODULE = 1mm;
use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

Gear(90);
```

## The static sun gear.

The sun gear is supposed to be a separate component in our planetary gear box.
We implement a `part SunGear` that has 90 teeth.

```mu
const MODULE = 1mm;
const SUN    = 90;

use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

// A yellow sun gear.
part SunGear() {
    #[color = "yellow"]
    Gear(SUN);
}

SunGear();
```
