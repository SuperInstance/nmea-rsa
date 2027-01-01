# nmea-rsa guide

## Sentence

```text
$--RSA,x.x,A,x.x,A*hh
```

Field 1 is starboard or single rudder angle. A leading minus is port. Field 2 is starboard status. Field 3 is port rudder angle. Field 4 is port status.

## Integer storage

Angles are tenths of a degree: `rsa_starboard_e1deg` and `rsa_port_e1deg`. Extra fractional digits are `Malformed`.

## Status letters

Both status letters stay on the lift when present. Starboard `A` and port `V` stay two facts.

## Missing angle

An empty angle field emits no angle fact. That absence is not zero. Status letters still emit when present.

## Community parse

`nmea-0183-rs` 0.9.16 stores optional `f32` angles plus status letters. `parse_frame` accepts a missing checksum. This crate requires the checksum and keeps integers.
