# Shows: how a value is shown to a reader

For the owner of the ICU adapter (`fs-lib-icu`). Pattern: Strategy. The trait is `fs_kernel_types::Shows`
(`fn show(&self, how: &ShowHow) -> shows::Shown`); the locale rules sit behind the port `fs_kernel_types::Formats`.

## What the adapter implements

`Formats` (module `shows`) has nine methods, each with a default that answers the canonical text, so the adapter
overrides what it knows. `NeutralFormats` is the empty implementation.

| Method | Call shape | Short / long example (de) | Used by |
|---|---|---|---|
| `date` | `(&Date, ShowLength, &Language) -> DisplayText` | `16.12.26` / `16. Dezember 2026` | `Shows for Date` |
| `time` | `(&Time, ShowLength, &Language)` | `14:30` / `14:30:00 Uhr` | `Shows for Time` |
| `date_time` | `(&DateTime, ShowLength, &Language)` (instant with offset) | `16.12.26, 14:30` / with zone | `Shows for DateTime` |
| `local_date_time` | `(&LocalDateTime, ShowLength, &Language)` | like `date_time`, no zone | `Shows for LocalDateTime` |
| `duration` | `(&Duration, ShowLength, &Language)` | `1 Std. 30 Min.` / `1 Stunde, 30 Minuten` (unit words, plurals) | `Shows for Duration` |
| `month_name` | `(&Date, ShowLength, &Language)` | `Dez.` / `Dezember` | later kinds, pickers |
| `weekday_name` | `(&Date, ShowLength, &Language)` | `Mi.` / `Mittwoch` | calendar views |
| `decimal_separator` | `(&Language) -> DecimalSeparator` | `,` | `Decimal`, `Measure` (later slice) |
| `plural_category` | `(u64, &Language) -> PluralCategory` | CLDR `one` / `other` | unit words, "in 3 days" |

Notes: the reader's own overrides (12/24 h, first weekday, date order; settings profile `look.format`) are applied by
the adapter instance the host builds into `ShowHow`; a value never reads settings. The machine form and the sort key
never depend on the reader (kit rows). A language without data answers the neutral text (never an error).

## Shipped languages

`data/shows.toml` lists them (one `[[language]]` block with a BCP 47 `tag`). It is data: fs-types reads none of it,
a test only proves each tag parses as `Language`. Proposed set: en, de, fr, es, it, pt, nl, pl, tr, ru, ar, hi, ja,
zh-Hans.

## First call shapes (host side)

```text
let how = ShowHow::new(Language::parse("de")?, ShowLength::Long, Arc::new(IcuFormats::new(overrides)));
let shown = date.show(&how);          // text 16. Dezember 2026, machine 2026-12-16, sort key 2026-12-16
let cell  = date.show_short(&how);    // 16.12.26
```

## Conformance

`fs_kernel_types::kit::shows::run(ascending, canonical, languages)` (feature `conformance`): every implementor runs it.
Rows: text not empty; machine form is the canonical text; neither machine form nor sort key depends on the reader;
sort keys order like the values; display with `NeutralFormats` is the canonical text; with `NeutralFormats` no
language changes the display; with a recording `Formats` the language and the length reach the port.
