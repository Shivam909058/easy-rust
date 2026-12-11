# Error Handling

Things go wrong: a file is missing, a number does not parse, an index is past
the end of a list. RT, like Rust, splits failures into two kinds:

- **Bugs**: the program is in a state it should never be in. The program stops
  with a *panic*.
- **Expected failures**: the file is not there, the user typed a word instead
  of a number. The function returns the failure as a value, and the caller
  decides what to do.

RT has no exceptions. A function that can fail says so in its signature, with
`T!`, so you can see from the outside which calls can go wrong.

- [Unrecoverable Errors with panic](ch09-01-panic.md)
- [Recoverable Errors with T! and ?](ch09-02-recoverable-errors.md)
- [Typed Errors](ch09-03-typed-errors.md)
- [To panic or Not to panic](ch09-04-to-panic-or-not.md)
