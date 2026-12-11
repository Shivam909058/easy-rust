# Writing Automated Tests

The compiler catches wrong types and unsafe memory use. It cannot know that
your discount function subtracts instead of adds. Tests check that: small
pieces of code that call your code and compare the result with what you expect.

Testing is built in. You write `test` blocks next to your code and run
`rt test`. There is nothing to install.

- [How to Write Tests](ch11-01-writing-tests.md)
- [Running Tests](ch11-02-running-tests.md)
- [Test Organization](ch11-03-test-organization.md)
