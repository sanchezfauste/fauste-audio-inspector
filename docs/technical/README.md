# Fauste Audio Inspector — Technical documentation

For developers and maintainers. The binding design is the spec,
[`docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`](../superpowers/specs/2026-12-24-fauste-audio-inspector-design.md).
These pages describe what is **implemented** and how.

| Document | Content |
|---|---|
| [Architecture](architecture.md) | Crates, dependency direction, design principles |
| [Decoding](decoding.md) | How samples stay exact, which faults are found and how, known limits |
| [Analysis](analysis.md) | How each detector works, how results combine, what they cannot see |
| [Calibration](calibration.md) | How often each result appeared on recordings of known origin, and what that does not show |
| [Release process](release-process.md) | The condition for the first release, versions, archives |
| [Testing](testing.md) | Test layout, fixtures, fuzzing, checks against local audio |

The implementation plans in [`docs/superpowers/plans`](../superpowers/plans)
record how each part was built.
