# Changelog

Versions follow ADR 0064 (0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.1.0 (unreleased; the tag v0.1.0 is set by the owner)

### English
- First registry version (W1): `fs-types` now comes from the registry `freesynergy` as `version = "0.1"` instead of a git `rev`; the lock file is no longer committed (a library resolves fresh); the old lock gate file `.fs-lock-sources.toml` is removed; `.cargo/config.toml` names the registry.
- `#[non_exhaustive]` on the enums and structs that will grow: `OriginChannel`, `Origin`, `Upgraded`, `Trigger`, `Alert`, `Issue`, `Error`, `Component`, `IcsPart`, `ReadRecurrence`, `Recurrence`, `ReadRule`, `RruleProblem`, `RecurrenceRule`, `RuleEnd`, `TzSource`, `RelativeTo`, `AlertAction` (RFC 8984 allows IANA-registered and vendor values for `action`; `relativeTo` is in the IANA registry too) and the structs made by `typed_object!` / `calendar_object!` (the macro also marks the structs of any crate that uses it, so it hits the consumers of that crate, e.g. of `Task` from fs-tasks-core, not the crate itself). Other crates can no longer write these as struct literals: new `Alert::new` and `Origin::new` (Factory method: required fields as arguments, the optional fields `None` and set by assignment; `RecurrenceRule::every` was already there); the model structs have `Default` (build with `Type::default()` and assign the fields, which stay public). Outputs of the crate (`Upgraded`, `Issue`, `IcsPart`, `ReadRule`, `ReadRecurrence`) get no constructor on purpose: consumers read them, they do not build them (an `Issue` is made through `validate::Ctx::bad`). Two more effects for consumers: a `match` on a marked enum outside the crate needs a `_` arm (e.g. the exhaustive `From<fs_jscalendar::Error>` in `fs-tasks-core/src/error.rs:76-84` and `fs-calendars-core/src/error.rs:81-84` stop compiling with E0004); struct literals and `..Default::default()` do not work from outside (E0639, e.g. `..Participant::default()` in `fs-calendars-app/src/backend/objects.rs:85`): use `Type::default()` and assign the fields, or `Participant::person`. New test `tests/outside_construct.rs` builds `Origin`, `Alert`, `RecurrenceRule` and `Participant` from outside the crate.
- Built and checked against `fs-types` 0.1.0 from the registry: no other code change.

### Deutsch
- Erste Registry-Fassung (W1): `fs-types` kommt jetzt aus dem Registry `freesynergy` als `version = "0.1"` statt aus einem git-`rev`; die Lock-Datei wird nicht mehr eingecheckt (eine Bibliothek loest frisch auf); die alte Gate-Datei `.fs-lock-sources.toml` entfaellt; `.cargo/config.toml` nennt das Registry.
- `#[non_exhaustive]` an den Enums und Structs, die wachsen werden: `OriginChannel`, `Origin`, `Upgraded`, `Trigger`, `Alert`, `Issue`, `Error`, `Component`, `IcsPart`, `ReadRecurrence`, `Recurrence`, `ReadRule`, `RruleProblem`, `RecurrenceRule`, `RuleEnd`, `TzSource`, `RelativeTo`, `AlertAction` (RFC 8984 erlaubt fuer `action` IANA-registrierte und herstellerspezifische Werte; `relativeTo` steht ebenfalls im IANA-Registry) und die Structs aus `typed_object!` / `calendar_object!` (das Makro markiert die Structs jedes Crates, das es nutzt, trifft also die Verbraucher jenes Crates, z. B. von `Task` aus fs-tasks-core, nicht das Crate selbst). Andere Crates koennen diese nicht mehr als Struct-Literal schreiben: neu `Alert::new` und `Origin::new` (Factory method: Pflichtfelder als Argumente, optionale Felder `None` und per Zuweisung gesetzt; `RecurrenceRule::every` gab es schon); die Modell-Structs haben `Default` (bauen mit `Typ::default()` und die weiterhin oeffentlichen Felder zuweisen). Ergebnis-Typen des Crates (`Upgraded`, `Issue`, `IcsPart`, `ReadRule`, `ReadRecurrence`) bekommen absichtlich keinen Konstruktor: Verbraucher lesen sie, sie bauen sie nicht (ein `Issue` entsteht ueber `validate::Ctx::bad`). Zwei weitere Folgen fuer Verbraucher: ein `match` auf einen markierten Enum ausserhalb des Crates braucht einen `_`-Zweig (z. B. das erschoepfende `From<fs_jscalendar::Error>` in `fs-tasks-core/src/error.rs:76-84` und `fs-calendars-core/src/error.rs:81-84` wird zu E0004); Struct-Literale und `..Default::default()` gehen von ausserhalb nicht (E0639, z. B. `..Participant::default()` in `fs-calendars-app/src/backend/objects.rs:85`): `Typ::default()` nehmen und die Felder zuweisen, oder `Participant::person`. Neuer Test `tests/outside_construct.rs` baut `Origin`, `Alert`, `RecurrenceRule` und `Participant` von ausserhalb des Crates.
- Gebaut und geprueft gegen `fs-types` 0.1.0 aus dem Registry: keine weitere Code-Aenderung.

## 0.0.8 (never tagged; folded into 0.1.0)

- Only the pin changes: `fs-types` lifted to rev ddd9e136b316d79dd2f8d0de7964fcbc24f195e0 (adds `SecretId`, same version 0.0.8), so the dependants see one `fs-types`. No code change.
- Auf Deutsch: Nur der Pin aendert sich: `fs-types` auf rev ddd9e136b316d79dd2f8d0de7964fcbc24f195e0 (neu: `SecretId`, gleiche Version 0.0.8), damit die Abhaengigen ein `fs-types` sehen. Keine Code-Aenderung.
- Only the pin changes: `fs-types` lifted to rev cf1b18d76ea6271cc54f5c0bb6f0520806df27cb (v0.0.8), the `fs-release` workflow pin to 7659dcc1074c81c8197af1d204b3425f0d78e6fe. No code change.
- Auf Deutsch: Nur der Pin aendert sich: `fs-types` auf rev cf1b18d76ea6271cc54f5c0bb6f0520806df27cb (v0.0.8), der `fs-release`-Workflow-Pin auf 7659dcc1074c81c8197af1d204b3425f0d78e6fe. Keine Code-Aenderung.
- Only the pin changes: `fs-types` is lifted from the tag `v0.0.6` to `rev = 722d3ce0156711d40cb278f2e835e865d9448290` (v0.0.7 line), so the dependants see exactly one `fs-types` in their graph. No code change.
- Auf Deutsch: Nur der Pin aendert sich: `fs-types` steht statt auf Tag `v0.0.6` auf `rev = 722d3ce0156711d40cb278f2e835e865d9448290` (Linie v0.0.7), damit die Abhaengigen genau ein `fs-types` im Graph haben. Kein Code geaendert.
- Every call into `calcard-next` runs in a panic seam (`shielded`); new golden test `tests/golden_recurrence.rs` (Berlin DST, UNTIL, EXDATE, RECURRENCE-ID, written back to iCalendar) and tests that `upgrade()` lifts 1.0 `recurrenceRules` (one rule -> `recurrenceRule`; further rules kept in `freesynergy.net:legacy` with a note). No library code change in this correction.
- Auf Deutsch: Jeder Aufruf in `calcard-next` laeuft in einer Panic-Naht (`shielded`); neuer Golden-Test `tests/golden_recurrence.rs` und Tests, dass `upgrade()` die 1.0-`recurrenceRules` hebt (eine Regel -> `recurrenceRule`; weitere bleiben in `freesynergy.net:legacy` mit Notiz). Kein Bibliothekscode in dieser Korrektur geaendert.

## 0.0.7

- Only pins and the address change: the `fs-types` git URL is now `https://github.com/FreeSynergy-Net/fs-types` (tag `v0.0.6` unchanged), the workflow pins to `fs-release` are raised to `9eed5c95eb7311f2b68266a012ec778f51e3ac38` (v0.0.18). The lock holds exactly one `fs-types` source (the Net URL). No code change.
- Auf Deutsch: Nur Pins und Adresse aendern sich: die git-URL von `fs-types` ist jetzt `https://github.com/FreeSynergy-Net/fs-types` (Tag `v0.0.6` unveraendert), die Workflow-Pins auf `fs-release` stehen auf `9eed5c95eb7311f2b68266a012ec778f51e3ac38` (v0.0.18). Die Sperrdatei enthaelt genau eine `fs-types`-Quelle (die Net-URL). Kein Code geaendert.

## 0.0.6

- Only the pin changes: `fs-types` is lifted to the tag `v0.0.6` (was `v0.0.4`); the git URL stays `https://github.com/FreeSynergy/fs-types` (the URL change follows later in one wave). No code change.
- Auf Deutsch: Nur der Pin aendert sich: `fs-types` steht auf Tag `v0.0.6` (vorher `v0.0.4`); die git-URL bleibt `https://github.com/FreeSynergy/fs-types` (die URL-Umstellung folgt spaeter in einer Welle). Kein Code geaendert.

## 0.0.5

- Only the pin changes: `fs-types` is lifted to the tag `v0.0.4` of `FreeSynergy/fs-types` (was `v0.0.1`), so the chain (calendar, tasks, objects, rpc) stays on one `fs-types` (plan chain-lift, option A). The lock holds exactly one `fs-types` source. No code change was needed.
- Auf Deutsch: Nur der Pin aendert sich: `fs-types` steht jetzt auf Tag `v0.0.4` von `FreeSynergy/fs-types` (vorher `v0.0.1`), damit die Kette bei einem `fs-types` bleibt. Der Lock hat genau eine `fs-types`-Quelle. Kein Code geaendert.

## 0.0.4

- Only the pin changes: `fs-types` now comes directly from its own repository, the tag `v0.0.1` of `FreeSynergy/fs-types` (was the tag `v0.0.26` of `fs-interfaces`; ADR 0093). `fs-interfaces` is no longer in the lock, so the lock holds exactly one `fs-types` source. Workflow pin `fs-release` `@v0.0.10` (was `@main`); `.fs-lock-sources.toml` with `strict = true`. No code change.
- Auf Deutsch: Nur der Pin aendert sich: `fs-types` kommt direkt aus dem eigenen Repo (Tag `v0.0.1` von `FreeSynergy/fs-types`, vorher `fs-interfaces` v0.0.26; ADR 0093); `fs-interfaces` ist nicht mehr im Lock. Workflow-Pin `fs-release` `@v0.0.10`; Lock-Pruefung streng. Kein Code geaendert.

## 0.0.3

- Only the pin changes: `fs-types` points to the tag `v0.0.26` of `fs-interfaces` (was `v0.0.22`), so that a program that uses `fs-jscalendar`, `fs-objects` and `fs-rpc` has exactly one `fs-types` in its lock (ADR 0092, accepted). No code change.
- Auf Deutsch: Nur der Pin aendert sich (`fs-types` aus `fs-interfaces` v0.0.26 statt v0.0.22); kein Code geaendert.

## 0.0.2

- New modules `recurrence` (typed `RecurrenceRule`, `Recurrence::{Rule, Original}`, RRULE reader/writer for the D5 subset), `origin` (`Origin`, `OriginChannel`) and `alert` (`Alert`, `Trigger`, `RelativeTo`, `AlertAction`): the typed types calendar and tasks share. Conversion from the calendar stand-ins is lossless both ways.
- New dependency `fs-types`, pinned to the tag `v0.0.22` of `fs-interfaces`.
- `parse_rrule_in` (UTC `UNTIL` to the zone's wall clock), `to_rrule_for(date_only)`, RFC 5545 combination checks, typed `OriginalText` error.
- `to_rrule_in(zone)` (UTC `UNTIL` export), `parse_rrule_in` returns `ReadRule` with `until_adjusted` (date `UNTIL` with a timed start counts the whole day), `YYYYMMDDZ` refused; zone arithmetic through the crate's own `time::Zone`.
- Existing parser, writer and `model` are unchanged.
