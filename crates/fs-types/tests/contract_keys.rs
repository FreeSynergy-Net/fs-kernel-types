//! Test cases of `KindKey` and `CommandKey` (0.7.0 #1 package 2). Interface only: the list, the bodies follow.
//!
//! Pattern: Specification (the shared `check_name`, feature `conformance`, plus the cases of the two joins).
//!
//! 1. `KindKey` kit: good `task`, `note.document`, `a-b_c.1`, 64 bytes; bad empty, `Task`, `1note`, `.note`,
//!    `note document`, `nöte` (all `Character`), 65 bytes (`TooLong`).
//! 2. `CommandKey` kit: good `person.update`, `planning.column.create`, `a.b`, 128 bytes; bad empty, `person`,
//!    `.update`, `person.`, `person..update`, `Person.update`, `person.*`, `person update`, `1a.b` (`Character`),
//!    129 bytes (`TooLong`).
//! 3. `CommandKey::of(task, "create")` is `task.create`; `of(task, "member.add")` is `task.member.add`.
//! 4. `of` refuses an empty word, a word with a leading or trailing dot, an upper-case word, and a too long join.
//! 5. `word_of`: `task.create` for `task` is `create`; for `tas` and `board` it is `None`; `note.document.create` for
//!    `note` is `document.create` and for `note.document` is `create`.
//! 6. `BTreeMap<CommandKey, _>` and `HashSet<CommandKey>` are found by `&str`; a malformed text is not found.
