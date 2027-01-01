# nmea-rsa agent contract

## Call

- `lift_sentence(source_id, line) -> Lifted`
- `lift_log(text) -> Vec<(line_number, Lifted)>`
- `facts_as_lines(facts) -> String`
- `xor_checksum(payload) -> u8`
- `RSA_STATUS_LETTERS` is `AV`

## Success

`Lifted::Facts` is a non-empty vector. Every fact has the same `source_id` and the same original `sentence`. Predicates are only `sentence`, `rsa_starboard_e1deg`, `rsa_starboard_status`, `rsa_port_e1deg`, `rsa_port_status`, and `lifted_from`.

| Predicate | Arguments | When emitted |
|---|---|---|
| `sentence` | `source_id`, `'rsa'`, talker | every accepted RSA |
| `rsa_starboard_e1deg` | `source_id`, integer tenths | starboard angle present |
| `rsa_starboard_status` | `source_id`, `'A'` or `'V'` | starboard status present |
| `rsa_port_e1deg` | `source_id`, integer tenths | port angle present |
| `rsa_port_status` | `source_id`, `'A'` or `'V'` | port status present |
| `lifted_from` | `source_id`, original sentence | every accepted RSA |

## Failure

`Lifted::Rejected` means emit nothing for that line. Do not retry by stripping the checksum.

## Invariants

- Integers stay integers.
- Both status letters stay when present.
- A missing angle is not zero. Angle `0.0` is stored as `0`.
- Source identity stays on every fact.
- The checksum is required.

## Out of scope

Serial I/O, framing, ROT, VBW, HDM, AIS, unit conversion, and classifying VOID.

## Does not prove

A successful lift does not prove that the rudder sensor is certified.

A missing angle does not prove angle `0`.

Status `V` does not prove a zero angle.

A good checksum does not prove the talker.
