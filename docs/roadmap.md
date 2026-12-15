# Roadmap after M4

M0–M4 are done (see the table in the README). This document plans the next milestones in priority order. Each one starts with an ADR or an ADR amendment where it changes what UPS-BMC sends to a UPS.

Most of the reference material comes from Network UPS Tools: `drivers/mge-hid.c`, `apc-hid.c`, `cps-hid.c` and `tripplite-hid.c` in `networkupstools/nut`, and the device dumps in `networkupstools/nut-ddl`.

## M5: UPS settings

Goal: change the settings people actually ask about, safely (ADR-0003: allowlist, value validation, read-back check, one writable field per report).

What the Eaton 5E 900 (fw 01.02.0009) allows, from its descriptor in `fixtures/hid/`:

| Setting | HID field | Report | Writable on the 5E |
|---|---|---|---|
| Beeper | `UPS.PowerSummary.AudibleAlarmControl` | 0x14 | yes (done in M1) |
| Output voltage | `UPS.Flow.ConfigVoltage` | 0x13 | yes, alone in its report |
| Low-battery charge | `UPS.PowerSummary.RemainingCapacityLimit` | 0x08 | **no**: Constant, reads 5 % |
| Low-battery runtime | `UPS.PowerSummary.RemainingTimeLimit` | – | not present |

Work:
1. ADR-0003 amendment:
   - Output voltage takes values from a per-model list (NUT `nominal_output_voltage_info`; the 5E offers 220/230/240 V).
   - It needs a confirmation in the UI and is refused while on battery or overloaded.
   - The low-battery thresholds use `RemainingCapacityLimitSetting` and `RemainingTimeLimit` where the descriptor makes them writable (other models).
2. `ups-source`: generalise `control.rs` from the single beeper target to an allowlist of `(Target, allowed values)` and keep `supports()` as the gate.
3. API: `POST /api/v1/settings/output-voltage` and `.../low-battery`, plus capabilities in `/status`.
4. UI: show a setting only when the capability is present, with a confirmation dialog.
5. Tests: the 5E fixture says yes to output voltage and no to the low-battery charge. Add a synthetic descriptor where both are writable.

## M6: more UPS brands

Goal: "other models should work" becomes tested.

1. **Flow collections by FlowID.** `Mapping::build` takes the first `UPS.Flow.*` match. Larger Eaton/MGE units have several Flows (input, output, UPS), and NUT addresses them as `UPS.Flow.[4]`. Read `FlowID` and choose the collection.
2. **More candidate paths**:
   - beeper: `UPS.BatterySystem.Battery.AudibleAlarmControl`, `UPS.AudibleAlarmControl`
   - load and voltages: the APC and CyberPower paths from NUT's subdrivers
3. **Vendor fixes.**
   - Many CyberPower models scale their voltages wrongly in the report descriptor. NUT's `cps-hid.c` corrects the descriptor before parsing.
   - APC uses vendor pages for some values.
   - Port the fixes as small, tested functions keyed by vendor ID.
4. **Fixtures.**
   - Add descriptor fixtures from `hid-probe` captures users send in (the bug-report template already asks for one).
   - Use `nut-ddl` dumps (NUT variable values, not descriptors) to check that our values match NUT's for the same model.

## M7: UPS alarms and charger state

1. Map `PresentStatus.InternalFailure` and `PresentStatus.CommunicationLost` (both in the 5E descriptor) to `ALARM` and `ups.alarm`, with an event, a desktop notification and a remote notification.
2. Show the charger mode and type where the UPS exposes them (NUT `battery.charger.status` / `battery.charger.type`).
3. UPS battery self-test (`UPS.BatterySystem.Battery.Test`: quick, deep, stop) only on models that have it; the 5E doesn't. This is a command, so it needs its own ADR-0003 amendment. Lowest priority.

## M8: signing and polish

1. **Code signing.** Sign the installer and executables in `release.yml` (SignPath's free plan for open source, or Azure Trusted Signing), so SmartScreen stops warning.
2. **Sleep and resume.**
   - Listen for Windows power notifications in the collector.
   - Record sleep as a known monitoring gap.
   - Don't raise "UPS connection lost/restored" notifications for it.
3. **chrono → jiff.** chrono is unmaintained (RUSTSEC-2026-0543, ignored in `deny.toml` until then). Move the time handling in every crate to `jiff`, keeping the stored formats (epoch milliseconds, RFC 3339) unchanged.
4. **Update hint.** Optionally show when a newer release exists (one GitHub API call a day, off by default).

## Ongoing

- Watch NUT's `mge-hid.c` for Eaton 5E changes. The "OL CHRG at 100 %" fix came from there.
- Keep Dependabot updates flowing. Their PRs skip the title check, so they only need a green CI.
