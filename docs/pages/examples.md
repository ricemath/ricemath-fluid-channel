# Worked examples

These examples use SI units and caller supplied values.

## Measure a rectangular channel

A channel is 3 m wide and the water is 1 m deep. The cross section has 3 m² of water and a hydraulic radius of 0.6 m.

```rust
use ricemath_fluid_channel::{flow_area, hydraulic_radius, Section};

fn main() -> Result<(), ricemath_fluid_channel::Error> {
    let section = Section::Rectangular { width: 3.0_f64 };
    let area = flow_area(section, 1.0)?;
    let radius = hydraulic_radius(section, 1.0)?;
    println!("area={area:.1} m^2, hydraulic radius={radius:.1} m");
    Ok(())
}
```

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=3.0, kind=channel.SectionKind.RECTANGULAR)
area = channel.flow_area(section, depth=1.0)
radius = channel.hydraulic_radius(section, depth=1.0)
print(f"area={area:.1f} m^2, hydraulic radius={radius:.1f} m")
```

```text
area=3.0 m^2, hydraulic radius=0.6 m
```

The radius helps describe how the channel shape carries water.

## Check flow speed against a surface wave

A 1 m wide rectangular channel carries 1 m³/s at a depth of 1 m. With gravity set to 1 m/s², the Froude number and critical depth are both 1.

```rust
use ricemath_fluid_channel::{critical_depth, froude_number, Section};

fn main() -> Result<(), ricemath_fluid_channel::Error> {
    let section = Section::Rectangular { width: 1.0_f64 };
    let froude = froude_number(section, 1.0, 1.0, 1.0)?;
    let critical = critical_depth(section, 1.0, 1.0)?;
    println!("Froude number={froude:.1}, critical depth={critical:.1} m");
    Ok(())
}
```

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=1.0, kind=channel.SectionKind.RECTANGULAR)
froude = channel.froude_number(section, depth=1.0, discharge=1.0, g=1.0)
critical = channel.critical_depth(section, discharge=1.0, g=1.0)
print(f"Froude number={froude:.1f}, critical depth={critical:.1f} m")
```

```text
Froude number=1.0, critical depth=1.0 m
```

A Froude number of 1 marks critical flow for these inputs.

## Find the other depth with equal energy

A 1 m wide rectangular channel is 1 m deep and carries 4 m³/s. With gravity set to 8 m/s², the specific energy is 2 m and the alternate depth is about 1.618 m.

```rust
use ricemath_fluid_channel::{alternate_depth, specific_energy, Section};

fn main() -> Result<(), ricemath_fluid_channel::Error> {
    let section = Section::Rectangular { width: 1.0_f64 };
    let energy = specific_energy(section, 1.0, 4.0, 8.0)?;
    let alternate = alternate_depth(section, 1.0, 4.0, 8.0)?;
    println!("specific energy={energy:.1} m, alternate depth={alternate:.3} m");
    Ok(())
}
```

```python
import pyrmathfluidchannel as channel

section = channel.Section(width=1.0, kind=channel.SectionKind.RECTANGULAR)
energy = channel.specific_energy(section, depth=1.0, discharge=4.0, g=8.0)
alternate = channel.alternate_depth(section, depth=1.0, discharge=4.0, g=8.0)
print(f"specific energy={energy:.1f} m, alternate depth={alternate:.3f} m")
```

```text
specific energy=2.0 m, alternate depth=1.618 m
```

The alternate depth gives the other water level with the same specific energy and discharge.
