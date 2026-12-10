# roman-strict

Strict Roman numeral converter. It accepts canonical forms only and rejects bad subtractive pairs, repeated symbols, and values outside 1..3999.

```sh
cargo run --quiet -- MCMXCIV --to int
```

Output:

```text
1994
```

Reverse conversion:

```sh
cargo run --quiet -- 1994 --to roman
```

Exit code 2 means invalid input or bad arguments.

Tests: `cargo test`.
