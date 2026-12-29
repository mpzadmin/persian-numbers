// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Writing numbers as words.

use core::fmt::{self, Alignment, Write};

use crate::words::{AND, HUNDREDS, MILLIARD, MILLION, MINUS, SMALL, TENS, THOUSAND};

const MILLIARD_VALUE: u64 = 1_000_000_000;

pub(crate) fn write_cardinal(out: &mut dyn Write, value: i64) -> fmt::Result {
    if value < 0 {
        write!(out, "{MINUS} ")?;
    }
    write_magnitude(out, value.unsigned_abs())
}

/// Writes an ordinal. The value must be positive.
pub(crate) fn write_ordinal(out: &mut dyn Write, value: i64) -> fmt::Result {
    let value = value.unsigned_abs();
    if value % 10 == 3 && value % 100 != 13 {
        // "سه" becomes "سوم" instead of taking an ending.
        if value > 3 {
            write_magnitude(out, value - 3)?;
            write!(out, " {AND} ")?;
        }
        return out.write_str("سوم");
    }
    write_magnitude(out, value)?;
    out.write_str(if value % 100 == 30 {
        "\u{200c}ام"
    } else {
        "م"
    })
}

fn write_magnitude(out: &mut dyn Write, value: u64) -> fmt::Result {
    if value == 0 {
        return out.write_str(SMALL[0]);
    }
    let mut parts = Parts::new(out);
    let milliard_milliards = value / MILLIARD_VALUE / MILLIARD_VALUE;
    if milliard_milliards > 0 {
        write_below_milliard(parts.next()?, milliard_milliards)?;
        write!(parts.out, " {MILLIARD} {MILLIARD}")?;
    }
    let milliards = value / MILLIARD_VALUE % MILLIARD_VALUE;
    if milliards > 0 {
        write_below_milliard(parts.next()?, milliards)?;
        write!(parts.out, " {MILLIARD}")?;
    }
    let rest = value % MILLIARD_VALUE;
    if rest > 0 {
        write_below_milliard(parts.next()?, rest)?;
    }
    Ok(())
}

/// Writes 1 to 999,999,999.
fn write_below_milliard(out: &mut dyn Write, value: u64) -> fmt::Result {
    let mut parts = Parts::new(out);
    let millions = value / 1_000_000;
    if millions > 0 {
        write_below_thousand(parts.next()?, millions)?;
        write!(parts.out, " {MILLION}")?;
    }
    let thousands = value / 1000 % 1000;
    if thousands > 0 {
        let out = parts.next()?;
        if thousands > 1 {
            write_below_thousand(out, thousands)?;
            out.write_char(' ')?;
        }
        out.write_str(THOUSAND)?;
    }
    let rest = value % 1000;
    if rest > 0 {
        write_below_thousand(parts.next()?, rest)?;
    }
    Ok(())
}

/// Writes 1 to 999.
fn write_below_thousand(out: &mut dyn Write, value: u64) -> fmt::Result {
    let mut parts = Parts::new(out);
    let value = value as usize;
    let mut rest = value % 100;
    if value >= 100 {
        parts.next()?.write_str(HUNDREDS[value / 100 - 1])?;
    }
    if rest >= 20 {
        parts.next()?.write_str(TENS[rest / 10 - 2])?;
        rest %= 10;
    }
    if rest > 0 {
        parts.next()?.write_str(SMALL[rest])?;
    }
    Ok(())
}

/// Puts "و" between the parts of a number.
struct Parts<'a> {
    out: &'a mut dyn Write,
    first: bool,
}

impl<'a> Parts<'a> {
    fn new(out: &'a mut dyn Write) -> Self {
        Self { out, first: true }
    }

    fn next(&mut self) -> Result<&mut dyn Write, fmt::Error> {
        if !self.first {
            write!(self.out, " {AND} ")?;
        }
        self.first = false;
        Ok(self.out)
    }
}

/// Applies width, fill and alignment to text that is written in pieces.
///
/// Precision is ignored, because shortened text would be a different number.
pub(crate) fn pad(
    f: &mut fmt::Formatter<'_>,
    value: i64,
    write: fn(&mut dyn Write, i64) -> fmt::Result,
) -> fmt::Result {
    let Some(width) = f.width() else {
        return write(f, value);
    };
    let mut length = CharCount(0);
    write(&mut length, value)?;

    let padding = width.saturating_sub(length.0);
    let before = match f.align() {
        Some(Alignment::Right) => padding,
        Some(Alignment::Center) => padding / 2,
        Some(Alignment::Left) | None => 0,
    };
    let fill = f.fill();
    for _ in 0..before {
        f.write_char(fill)?;
    }
    write(f, value)?;
    for _ in before..padding {
        f.write_char(fill)?;
    }
    Ok(())
}

struct CharCount(usize);

impl Write for CharCount {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0 += text.chars().count();
        Ok(())
    }
}
