# µcad xtask utilities

## Run doc tests

```sh
cargo xtask doctest books/language > results.md
```

## Format the books, Markdown files and examples

Format the mdBooks in `docs`, the Markdown files, e.g. the READMEs, with their µcad code blocks,
and the µcad files in `examples`:

```sh
cargo xtask format
```

Only check that they are formatted, e.g. in CI:

```sh
cargo xtask format --check
```

A µcad code block with the flag `no_format`, e.g. ```` ```mu#no_format ````, is not formatted.

## Check README commands

Run the shell commands of all `README.md` files one by one, to check them manually:

```sh
cargo xtask check-readme
```

Each command can be run, skipped or the check quit. Commands run from the repository root,
a `cd` changes the directory for the following commands of its code block.
After a command ran, you decide if it worked. A summary lists all commands with their results.

Only list the commands, e.g. of one directory:

```sh
cargo xtask check-readme editors --list
```

## ❤️ Support the project

This crate is part of the [mucad project](https://mucad.org).

If you like this project, you can help us spend more time on it by donating:

<a href="https://opencollective.com/mucad/donate" target="_blank">
<img src="https://opencollective.com/mucad/donate/button@2x.png?color=blue" width=300 />
</a>
