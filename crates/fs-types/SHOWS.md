# Shows: how a value is shown to a reader

For the owner of the ICU adapter (`fs-lib-icu`). Pattern: Strategy. The trait is `fs_kernel_types::Shows`
(`fn show(&self, how: &ShowHow) -> shows::Presentation`); the locale rules sit behind the port `fs_kernel_types::Formats`.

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

The shipped languages are the languages of our text objects (one source). `data/shows.toml` lists them (one `[[language]]`
block with a BCP 47 `tag`). It is data: fs-types reads only the tags, for `shows::shipped_languages()`. No text-object language set exists as data in this
repo yet (the release languages are a settings-profile value, `Required`, owned by the text objects), so the list below
is a copy kept until that set exists; a test proves each tag parses as `Language`, is written canonically and appears
once. In code: `shows::shipped_languages()`. Card: gate the file against the text-object language set (same languages, no more, no less) as soon as it is
data. Current set: en, de, fr, es, it, pt, nl, pl, tr, ru, ar, hi, ja, zh-Hans.

## Design line

`Formats` stays locale data (dates, times, durations, separators, plural classes). Structural kinds (`Name`, `Address`)
implement `Shows` WITHOUT a new `Formats` method: they compose their text from their parts and the parts' own `Shows`.

## Kinds without locale data

`EmailAddress` (shown as it is; machine form the addr-spec) and `PhoneNumber` (grouped by the country rules of
`phonenumber`, the same for every reader; machine form E.164) take nothing from the reader and add no `Formats`
method. Their check is `kit::shows::run_verbatim`. A local phone number needs a default region from the caller
(profile or locale): `PhoneNumber::parse_in(typed, &locale)`.

## First call shapes (host side)

```text
let how = ShowHow::new(Language::parse("de")?, ShowLength::Long, Arc::new(IcuFormats::new(overrides)));
let presentation = date.show(&how);          // text 16. Dezember 2026, machine 2026-12-16, sort key 2026-12-16
let cell  = date.show_short(&how);    // 16.12.26
```

## Conformance

`fs_kernel_types::kit::shows::run(ascending, canonical, languages)` (feature `conformance`): every implementor runs it.
Rows: text not empty; machine form is the canonical text; neither machine form nor sort key depends on the reader;
sort keys order like the values; display with `NeutralFormats` is the canonical text; with `NeutralFormats` no
language changes the display; with a recording `Formats` the language and the length reach the port.
