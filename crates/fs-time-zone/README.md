# fs-kernel-types-time-zone: one zone, two sources

**This is a building block. Every program that turns a wall-clock time into an instant (calendars, tasks, a person's own zone) uses this `Zone`, so no program keeps its own zone code.**

- `Zone` is UTC or an IANA zone. `IanaZone` holds a `fs_kernel_types::TimeZoneName` (the one name type) and the rules; `to_utc`, `to_local` and `offset_at` live in the object. Ambiguous and missing local times follow RFC 5545 ("compatible").
- `ZoneSource` says where the rules come from: `SystemTzdb` (preferred, the tz database of the operating system) or `BundledTzdb` (fallback, the copy inside `jiff-tzdb`). `preferred()` takes the newest. `zone_names()` lists the names of the active source for a picker.
- On wasm there is no system database: `SystemTzdb::detect()` answers `ZoneProblem::NotOnThisPlatform` and the crate still compiles for `wasm32-wasip2` and `wasm32-unknown-unknown`.
- `kit::zone_source::run` is the conformance kit every source runs; `tests/zone_source_kit.rs` runs it for both sources and proves its rows with mutants.

Moved from `fs-jscalendar` (`time/zone.rs`, `source.rs`, `bundled.rs`, `system.rs`), now over the shared types. Written with the help of Claude (Anthropic).

License: MIT OR Apache-2.0.
