// Copyright (c) 2026 Masoud PourZahmatkesh
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Number words shared by writing and reading.

pub(crate) const AND: &str = "و";
pub(crate) const MINUS: &str = "منفی";
pub(crate) const THOUSAND: &str = "هزار";
pub(crate) const MILLION: &str = "میلیون";
pub(crate) const MILLIARD: &str = "میلیارد";

/// 0 to 19.
pub(crate) const SMALL: [&str; 20] = [
    "صفر",
    "یک",
    "دو",
    "سه",
    "چهار",
    "پنج",
    "شش",
    "هفت",
    "هشت",
    "نه",
    "ده",
    "یازده",
    "دوازده",
    "سیزده",
    "چهارده",
    "پانزده",
    "شانزده",
    "هفده",
    "هجده",
    "نوزده",
];

/// 20, 30 and so on to 90.
pub(crate) const TENS: [&str; 8] = ["بیست", "سی", "چهل", "پنجاه", "شصت", "هفتاد", "هشتاد", "نود"];

/// 100, 200 and so on to 900.
pub(crate) const HUNDREDS: [&str; 9] = [
    "صد",
    "دویست",
    "سیصد",
    "چهارصد",
    "پانصد",
    "ششصد",
    "هفتصد",
    "هشتصد",
    "نهصد",
];
