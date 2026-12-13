# Sun gear

`MODULE` is the *teeth size* of our gear.
Let's construct an [`involute gear`](`std::ops::InvoluteGearProfile`) with 90 teeth:

```mu,gear
const MODULE = 1mm;
std::geo2d::InvoluteGearProfile(90, MODULE);
```

## A gear part

```mu
const MODULE = 1mm;
use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

Gear(90);
```

## The static sun gear.

```mu
const MODULE = 1mm;
const SUN    = 90;

use std::geo2d::InvoluteGearProfile;

part Gear(teeth: Integer) {
    InvoluteGearProfile(module = MODULE, teeth).extrude(20mm);
}

part SunGear() {
    #[color = "yellow"]
    Gear(SUN);
}

SunGear();
```
