# Fauste Audio Inspector — Technical documentation

For developers and maintainers. The binding design is the spec,
[`docs/superpowers/specs/2026-12-24-fauste-audio-inspector-design.md`](../superpowers/specs/2026-12-24-fauste-audio-inspector-design.md).
These pages describe what is **implemented** and how.

| Document | Content |
|---|---|
| [Architecture](architecture.md) | Crates, dependency direction, design principles |
| [Decoding](decoding.md) | How samples stay exact, which faults are found and how, known limits |
| [Analysis](analysis.md) | How each detector works, how results combine, what they cannot see |
| [Signal processing](dsp.md) | The transforms and the checksums behind the detectors |
| [Calibration](calibration.md) | How often each result appeared on recordings of known origin, and what that does not show |
| [User interface](ui.md) | The window: its modules, threads, spectrogram and saved files |
| [Persistence](persistence.md) | What is kept between sessions, where, and when it counts |
| [Release process](release-process.md) | The condition for the first release, versions, packages, the website, its screenshots and translations |
| [Testing](testing.md) | Test layout, fixtures, fuzzing, checks against local audio |

The implementation plans in [`docs/superpowers/plans`](../superpowers/plans)
record how each part was built.

The [user guide](../user/README.md) is the source of the
[online guide](https://sanchezfauste.com/fauste-audio-inspector/guide/), which is also available
in ten other languages.
