# Checklist of fs-kernel-types

What is left to complete this repo. One open line per item; a done item is ticked in the same commit that does the work.

- [ ] `crates/fs-types/tests/inherit.rs:41` the batch-order test compares only the length of the catalog file, not its bytes; compare the bytes, and add a reversed batch to the conformance row K1 (`crates/fs-types/src/kit/inheritance.rs:71`).
- [ ] `crates/fs-types/src/describe/narrows.rs:56` narrowing a reference target to a kind that extends it is refused (only equal targets pass); allow it once kinds of kinds are referenced.
- [ ] `crates/fs-types/src/kit/inheritance.rs:223` the doc says rows K1 to K7 but the check also runs K8; fix the doc and split the file (241 lines) into one file per row.
- [ ] `crates/fs-types/src/describe/resolve.rs:73` `UnknownParent` could carry a hint when only the case differs from a known kind name (`object` against `Object`).
- [ ] Trait review C1: record the pinned version of a parent in the catalog file (`extends` carries names only today); this is MS-3.
- [ ] Trait review C2: an explicit `self` marker for command references instead of rebinding by name (needs a new schema field).
- [ ] Trait review C3: `TypeDescription.name`, `program` and `standard` stay `String` until the checked-name change CV-2b; `KindSheet::kind()` already returns `KindName`.
- [ ] MS-3: parent pinned versions in the catalog file (see C1), emitter side and reader side.
- [ ] `crates/fs-types/src/describe/resolve.rs` document that a child cannot extend a parent with parts this version does not know (the emitter must be at least as new as the catalogs it extends).
- [x] UN-1b: the `UnitTable` adapter over `octofhir-ucum` (pin exactly, feature `ucum`; build it on MSRV 1.89 in CI first; card: UCUM table terms of use in the licence list). 14.12.2026: `UcumTable`, builds on 1.89.0 (checked with the 1.89.0 toolchain); the terms-of-use card is the new line below.
- [ ] UN-1: `Quantity::moved_by` takes the step in the SAME dimension; a step in a separate difference dimension (`thermal-difference`) needs a data link between the two entries (decide with UN-2).
- [ ] UN-1: the generic data-entry registry base (cross-check D1) is not built: `Dimensions` is the plain `BTreeMap` registry of the review; extract the base when the second kind of it (task outcomes, deal kinds) needs it.
- [ ] UN-1 card C2: the unit prefixes `iso4217:`, `rec20:` and `ucum:` are case-sensitive (`UCUM:kg` reads as an own unit); decide once for all three lists (accept the scheme case-insensitively, write it lower case).
- [x] UN-1b card C3 (14.12.2026, `Lg`/`LgTimes2` units only; `Np`, `bit`, `[pH]` refused, see the card below): for UCUM special units (`B`, `dB`, `Np`, `B[SPL]` ...) the adapter's `UnitFactor` must be the log-domain factor (dB = 1/10 B), not the ratio function of the crate; reference levels (`B[SPL]`, `B[V]`) stay separate properties; kit test with `dB` and `B` from the real table.
- [ ] UN-1 card C4: money sums (cut T5) are not covered, `admit` refuses `iso4217:` units; decide in UN-2/UN-3 whether they go through a linear currency dimension or through `Measure` itself (one path only).
- [ ] UN-1b: the UCUM table terms of use (the UCUM specification and table are (c) Regenstrief Institute and the UCUM Organization, free to use with their notice) go into the licence list beside the crate `octofhir-ucum` (Apache-2.0); check the exact wording at ucum.org and name it where we list third-party licences.
- [ ] UN-1b: `UcumTable::factor` refuses with `BadFactor` a unit whose factor has 20 or more significant digits (the crate rounded it: `[in_us]`, `[ft_us]`, `[mi_us]`, `[pi]`, `Gb`, `Oe`) and special units that are no base-10 level or temperature point: `[degF]` (5/9, not terminating), `[degRe]` (5/4 K, exact: refused only because its special kind is not Celsius, it could be accepted like `Cel` later), `Np`, `bit`, `[pH]`, `hp_X`, `%[slope]`.
- [ ] UN-1b: ask upstream (octofhir-ucum) for a per-unit exact flag, so the digit limit (`ROUNDED_DIGITS` = 20, a rule over the table) can go; an issue from the user's profile, copy block to be supplied (CLAUDE.md 10).
- [ ] UN-1b: a unit whose dimension the table gives to several properties or none is refused with `BadFactor`: compounds (`km/h`, `mmol/L`, `mL/min`) but also `m2` (area) and `/min`; UN-1b cannot serve area or rates until UN-2 decides whether a dimension entry names the property of such units.
- [ ] UN-1 card C5: the places rule of a converted or summed value (`quantity/places.rs`) becomes part of the dimension's rounding data if someone needs it otherwise (CLAUDE.md 7a.10).
- [x] UN-1 card C6 (14.12.2026, tests/ucum_table.rs asserts `g`, `kg`, `[lb_av]` exist): the kit row K3 passes silently when the table lacks `g`, `kg` or `[lb_av]`; the kit test of the UN-1b adapter must assert that these codes exist.
- [ ] R-7 (rename wave): remove `crates/pointers`, the `crates/pointers/*` workspace glob and the pointer-probe step in `.github/workflows/semver.yml`; yank the three pointers `fs-types`, `fs-records`, `fs-conformance` (0.1.11) once every user has switched to the `fs-kernel-types*` names.
- [x] MV-2 (14.12.2026): fs-types base kind `CreativeWork` (fields only, grows).
- [ ] MV-2 card: `CreativeWork.look` (poster 2D, trailer video) is left out: there is no media variant system in this crate; add the field when the variants cut for media (`Look`/`Depiction`) lands.
- [ ] MV-2 card: the `licence` field is plain text by name; the module parses it with `fs-kernel-license` at its edge and refuses a bad expression; build that check in the first module that uses it (Movie).
- [ ] MV-2 card: the Recipe diamond test (`extends = [CreativeWork, ValueFlows Recipe]`, agreeing `name` and `description`) belongs in the recipe module too; this crate has the generic test (`tests/creative_work_base.rs`).
- [ ] MV-2 card: `name` becomes a text object (all languages in one object) when a basic type for text objects exists; `inLanguage` is single-valued until a multi-valued kit field exists.
