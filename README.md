# tomread

Read one or more keys from a TOML file and print the value. `--types` appends
the TOML type, `--list` prints the top level keys. Rust std only, no crates.

    $ cargo run -- examples/sample.toml package.name port
    tomread
    8080
    $ cargo run -- --types examples/sample.toml package.edition
    2021	integer

Keys are dotted paths. Arrays render comma separated.

    cargo test
