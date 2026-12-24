# Security policy

## Reporting a vulnerability

Please report vulnerabilities **privately** through GitHub's
[*Report a vulnerability*](https://github.com/sanchezfauste/fauste-audio-inspector/security/advisories/new)
form, not in a public issue. Include the version, the platform, and the
steps that trigger the problem. If a file triggers it, describe how it was
made; do not attach copyrighted audio. We aim to acknowledge reports within
a week.

Only the latest release is supported with fixes. Until the first release,
that is the `master` branch.

## Threat model

Fauste Audio Inspector is a local application:

- It makes **no network connections** and sends no telemetry.
- It opens audio files for reading only, and never writes next to them.
- Audio files and their tags are untrusted input: a malformed file gives a
  named error or a reported fault, never a crash.
- The code has no `unsafe` (the workspace lints forbid `unsafe_code`).
  Dependencies are checked by `cargo deny` (advisories, licences, sources)
  in CI.
