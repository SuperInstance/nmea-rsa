# nmea-rsa

`nmea-rsa` lifts one checksum-checked NMEA 0183 RSA sentence into integer starboard and port rudder angles and keeps both status letters. Angles are tenths of a degree. A missing angle is not zero.

Community `nmea-0183-rs` 0.9.16 stores optional `f32` angles. This crate keeps integers and requires the checksum.

This crate does not open a serial port. Source identity stays on every fact.

This is an independent crate. The library has no dependencies.

## Install

The library name is `nmea_rsa`.

```rust
use nmea_rsa::{lift_sentence, Arg, Lifted};

match lift_sentence("nmea1", "$IIRSA,10.5,A,-2.3,A*58") {
    Lifted::Facts(facts) => {
        let starboard = facts.iter().find(|fact| fact.pred == "rsa_starboard_e1deg").unwrap();
        assert_eq!(starboard.args[1], Arg::Int(105));
    }
    Lifted::Rejected(reason) => println!("rejected: {reason:?}"),
}
```

## Level 1 — checksum required

A missing or bad checksum emits no facts.

## Level 2 — two angles and two status letters

Starboard `10.5` is `105`. Port `-2.3` is `-23`. Status letters stay on `rsa_starboard_status` and `rsa_port_status`.

## Level 3 — missing angle is not zero

`$IIRSA,,A,,A*40` emits both status letters and no angle facts.

## Level 4 — what a successful lift does not prove

A good checksum does not prove the rudder sensor. A missing angle is not zero. Status `V` is not a zero angle.

## For agents

1. Require the checksum.
2. Keep angles as integers.
3. Keep both status letters.
4. Do not invent a missing angle as zero.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
