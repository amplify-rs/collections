#![cfg(feature = "ascii")]

use collections::ascii::{AsciiChar, AsciiStr, HexLower, astr};

#[test]
fn ascii_reexport_works_without_requiring_alloc() {
    const HEX: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);
    assert_eq!(HEX.as_str(), "deadbeef");
    assert_eq!(HEX.len(), 8);
    assert_eq!(AsciiChar::try_from(b'A'), Ok(AsciiChar::A));
}

#[cfg(feature = "alloc")]
#[test]
fn alloc_feature_activates_ascii_string_collection_traits() {
    use collections::ascii::{AsciiString, ascii};
    use collections::{Collection, CollectionBase, CollectionBytes, CollectionCapacity};

    let mut s: AsciiString<HexLower> = ascii!("ab", HexLower);
    assert_eq!(s.item_count(), 2);
    assert_eq!(s.byte_len(), 2);
    assert_eq!(CollectionCapacity::try_push(&mut s, HexLower::f), Ok(()));
    assert_eq!(s.as_str(), "abf");

    let mut reserved = <AsciiString as Collection>::with_capacity(8);
    CollectionBase::push(&mut reserved, AsciiChar::Z);
    assert_eq!(reserved.as_str(), "Z");
}
