# Changelog

## 2.0.0 - 2026-12-25

- **`Ask` counted an answer twice when it was given twice**, and could settle wrongly. It now keeps the voices in a list that you give it: `Ask::new(&weights, &mut voices)`. Late, repeated and corrected answers count once. If you use `Ask` from 1.0.0, change over.
- New: `Ask::with_bar`, for "all must say yes" and other limits, and `Ask::missing`.
- `tally`, `Vote` and `Cell` are unchanged, and so is `c/qthe.h`.

A newcomer who tried the library found this. All our own tests had passed.

## 1.0.0 - 2026-12-25

The rebuild on the fourth state. The version before is in `first/`.
