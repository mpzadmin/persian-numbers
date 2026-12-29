# persian-numbers

[![crates.io](https://img.shields.io/crates/v/persian-numbers.svg)](https://crates.io/crates/persian-numbers)
[![docs.rs](https://img.shields.io/docsrs/persian-numbers)](https://docs.rs/persian-numbers)
[![CI](https://github.com/mpzadmin/persian-numbers/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mpzadmin/persian-numbers/actions/workflows/ci.yml)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](#minimum-rust-version)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Whole numbers as Persian words, and Persian words as whole numbers, for Rust.

- Cardinals ("بیست و سه") for every `i64`, and ordinals ("بیست و سوم") from 1 upwards
- The words written for a number always read back as the same number
- Strict reading: unclear text returns an error, and a wrong word is reported with its byte offset
- No dependencies, no allocation, no unsafe code, works without `std`

## Usage

```sh
cargo add persian-numbers
```

```rust
use persian_numbers::{Cardinal, Ordinal, ParseNumberError};

fn main() -> Result<(), ParseNumberError> {
    assert_eq!(Cardinal::new(1405).to_string(), "هزار و چهارصد و پنج");
    assert_eq!("منفی بیست و سه".parse::<Cardinal>()?.get(), -23);

    let third = Ordinal::new(3).expect("3 is positive");
    assert_eq!(third.to_string(), "سوم");
    assert_eq!("صد و سی ام".parse::<Ordinal>()?.get(), 130);

    // "و" is missing before the word at byte 9.
    assert_eq!(
        "بیست سه".parse::<Cardinal>(),
        Err(ParseNumberError::UnexpectedWord { position: 9 })
    );
    Ok(())
}
```

## Written form

| Number | Cardinal | Ordinal |
|---|---|---|
| 1 | یک | یکم |
| 30 | سی | سی‌ام |
| 100 | صد | صدم |
| 1,000 | هزار | هزارم |
| 1,000,000 | یک میلیون | یک میلیونم |
| 10^12 | هزار میلیارد | هزار میلیاردم |
| 1.5 × 10^12 | هزار و پانصد میلیارد | هزار و پانصد میلیاردم |
| 10^18 | یک میلیارد میلیارد | یک میلیارد میلیاردم |

Persian sources disagree on the names above میلیارد (10^9), so none of them is written or read. Larger numbers are counted in milliards.

## Reading

These variants are accepted besides the written form:

- the Arabic letters ي, ى and ك
- any white space, or a half-space (U+200C), between words
- "یک هزار" for "هزار", and "یکصد" or "یک صد" for "صد"
- separated hundreds, such as "شش صد"
- "هیجده" for "هجده"

Ordinals have a few more rules, because some of them look like fractions:

| Text | Read as |
|---|---|
| اول | 1st, only as the complete text |
| بیست و اول | Error. Use "بیست و یکم" |
| یکصدم | 100th |
| یک صدم, پنج صدم | Error. Usually 1/100 and 5/100 |
| یک هزارم | Error. Usually 1/1000. Use "هزارم" |
| پنج هزارم | 5000th |
| یک میلیونم | 1,000,000th |

## Not included

Decimals and fractions, digits such as "۱۲ هزار", currency, numbers inside a sentence, informal spellings, and the ordinal forms "اولین" and "سومین".

## Testing

`cargo test` writes and reads every number from -1,000,000 to 1,000,000, and samples across the whole range of `i64`.

A separate program compares cardinals below 10^12 with the [parsitext](https://crates.io/crates/parsitext) crate. It is not part of the published package, so run it from a checkout of the GitHub repository:

```sh
cargo run --release --manifest-path cross-check/Cargo.toml
```

## Minimum Rust version

1.85

## License

Licensed under either the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your option.

Copyright (c) 2026 Masoud PourZahmatkesh
