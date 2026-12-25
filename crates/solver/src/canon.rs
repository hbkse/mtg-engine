//! The canonical key of a state: the same for two states only when they're
//! the same but for numbering.
//!
//! A state is keyed by its whole serialized form (every field of
//! `GameState`, through serde, so a field added to the engine is covered
//! without a change here), except:
//!
//! - the pure outputs and per-`apply` inputs `log`, `replacement_choices`
//!   and `replacement_order` (no rule reads them:
//!   they never change what happens next);
//! - the allocation counters `next_object_id` and `next_timestamp`;
//! - the card table (`card_table`): the definitions the game may need,
//!   which only grows, as the solver's `apply` adds what the rules ask for
//!   (`play::apply`), so it never changes what happens;
//! - object ids (`ObjectId`, wherever they appear: zones, the objects map,
//!   targets, attachments, history, last-known information, ...) are
//!   replaced by their rank among all the ids in the state, and the
//!   engine's timestamps and the identities it draws from the same counter
//!   (combat phases, delayed-trigger keys, permission groups, shields: the
//!   fields and variants [`STAMPS`] names) by their rank among all of them.
//!   Every other number is kept as it is. (A `usize`, the index of a mode or
//!   of an ability, is written as a `u64` is, so only the name tells them
//!   apart. A name missing from the list only merges less.)
//!
//! Soundness: two states with the same key differ only in the numbering of
//! ids and timestamps, in a way that keeps their order, and in the counters
//! the next ones are drawn from, which always give a number above every one
//! in use. The engine only compares ids and timestamps (equality, order;
//! rule 613.7's timestamp order), never does arithmetic on them, so
//! applying the same action (renumbered alike) to either gives results
//! that again differ only in numbering: the futures are the same. Zone
//! orders (battlefield, library, hand, graveyard, stack) are kept as they
//! are, since the blocking policy's tie-break and the engine's iteration
//! order read them.
//!
//! With [`Canon::mana_spent_lengths`] (`moves::Context`: when no card the
//! game can bring in reads the types or sources of mana spent), the records
//! of mana spent (`mana_spent_to_cast`, `mana_spent_snow`,
//! `mana_spent_sources`, a stack entry's `mana_spent` and `event_mana`) are
//! keyed by their length only: the engine copies them from object to
//! object and reads them only through the quantities and effects that
//! cards name (`ColorsOfManaSpentToCast`, `ManaOfTypeSpentToCast`,
//! `ManaFromSourcesSpentToCast`, `SnowManaOfItsColorsSpentToCast`,
//! `ManaSpentToActivate`, `EventManaSpent`, `NoteManaSpent`) and through
//! their length ("the amount of mana spent"), so two states that differ
//! only in which colors paid a generic cost have the same futures (the
//! same lines, the same outcomes). Paying {1} with a land that taps for
//! any color is then one state, not five.
//!
//! The key is a 128-bit hash (SipHash-1-3, twice, with different prefixes)
//! of that canonical form; a collision (probability about n²/2¹²⁹ for n
//! states) would merge two different states.

use mtg_engine_core::GameState;
use serde::ser::{self, Serialize};
use std::hash::{DefaultHasher, Hasher};

/// A 128-bit canonical key.
pub type Key = u128;

/// What a key may leave out besides the fixed fields, as the puzzle's
/// cards allow (`moves::Context::of`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Canon {
    /// The records of mana spent are keyed by their length only, and not at
    /// all by the sources it came from ([`MANA_SOURCES`]).
    pub mana_spent_lengths: bool,
}

impl Canon {
    /// Nothing left out but the fixed fields.
    pub const EXACT: Canon = Canon {
        mana_spent_lengths: false,
    };
}

/// The records of mana spent ([`Canon::mana_spent_lengths`]).
pub(crate) const MANA_SPENT: [&str; 4] = [
    "mana_spent_to_cast",
    "mana_spent_snow",
    "mana_spent",
    "event_mana",
];

/// The record of which sources made the mana spent, an entry each: even their
/// number tells sources apart.
pub(crate) const MANA_SOURCES: &str = "mana_spent_sources";

/// The fields and variants that hold timestamps, or identities drawn from
/// the same counter.
pub(crate) const STAMPS: [&str; 15] = [
    "timestamp",
    "counter_timestamps",
    "shield",
    "given_by",
    "stops",
    "ends",
    "key",
    "group",
    "id",
    "extra_combat_ids",
    "combat_phase_id",
    "extra_turn",
    "phases_after_main_phase",
    "EndStepOfExtraTurn",
    "BeginningOfAddedCombat",
];

/// The canonical key of `s`, nothing left out but the fixed fields.
pub fn key(s: &GameState) -> Key {
    key_with(s, Canon::EXACT)
}

/// The canonical key of `s` under `canon`.
pub fn key_with(s: &GameState, canon: Canon) -> Key {
    let mut w = Writer {
        canon,
        ..Writer::default()
    };
    s.serialize(&mut w).expect("states serialize");
    w.finish()
}

#[derive(Default)]
struct Writer {
    canon: Canon,
    bytes: Vec<u8>,
    /// Where an object id goes in `bytes`, and its value.
    ids: Vec<(usize, u32)>,
    /// Where a counter-drawn u64 goes, and its value.
    stamps: Vec<(usize, u64)>,
    /// Inside the random generator: nothing in it is left out.
    raw_u64: u32,
    /// Inside a field or variant of `STAMPS`.
    stamping: bool,
    /// How many structs deep the serializer is: 1 inside the top-level
    /// `GameState`'s own fields.
    depth: u32,
}

const T_BOOL: u8 = 1;
const T_INT: u8 = 2;
const T_STAMP: u8 = 3;
const T_STR: u8 = 4;
const T_NONE: u8 = 5;
const T_SOME: u8 = 6;
const T_SEQ: u8 = 7;
const T_MAP: u8 = 8;
const T_END: u8 = 9;
const T_UNIT: u8 = 10;
const T_VARIANT: u8 = 11;
const T_STRUCT: u8 = 12;
const T_FIELD: u8 = 13;
const T_ID: u8 = 14;
const T_FLOAT: u8 = 15;
const T_BYTES: u8 = 16;

impl Writer {
    fn tag(&mut self, t: u8) {
        self.bytes.push(t);
    }
    fn int(&mut self, v: i128) {
        self.tag(T_INT);
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    /// A field written as `canon` asks: a record of mana spent (a list)
    /// as its length only.
    fn field<T: ?Sized + Serialize>(&mut self, key: &'static str, value: &T) -> R {
        if self.canon.mana_spent_lengths && key == MANA_SOURCES {
            return Ok(());
        }
        if self.canon.mana_spent_lengths && MANA_SPENT.contains(&key) {
            let mut probe = LenProbe(None);
            let _ = value.serialize(&mut probe);
            if let Some(n) = probe.0 {
                self.tag(T_FIELD);
                self.str(key);
                self.tag(T_SEQ);
                self.int(n as i128);
                return Ok(());
            }
        }
        self.tag(T_FIELD);
        self.str(key);
        let was = std::mem::replace(&mut self.stamping, STAMPS.contains(&key));
        let r = value.serialize(&mut *self);
        self.stamping = was;
        r
    }
    fn str(&mut self, v: &str) {
        self.tag(T_STR);
        self.bytes
            .extend_from_slice(&(v.len() as u32).to_le_bytes());
        self.bytes.extend_from_slice(v.as_bytes());
    }
    fn finish(mut self) -> Key {
        // Ranks: ids among ids, stamps among stamps.
        let mut ids: Vec<u32> = self.ids.iter().map(|(_, v)| *v).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut stamps: Vec<u64> = self.stamps.iter().map(|(_, v)| *v).collect();
        stamps.sort_unstable();
        stamps.dedup();
        for (pos, v) in &self.ids {
            let rank = ids.binary_search(v).expect("collected") as u32;
            self.bytes[*pos..*pos + 4].copy_from_slice(&rank.to_le_bytes());
        }
        for (pos, v) in &self.stamps {
            let rank = stamps.binary_search(v).expect("collected") as u64;
            self.bytes[*pos..*pos + 8].copy_from_slice(&rank.to_le_bytes());
        }
        hash(&self.bytes)
    }
}

/// The 128-bit hash of `bytes`.
pub(crate) fn hash(bytes: &[u8]) -> Key {
    let mut a = DefaultHasher::new();
    a.write_u8(0xA5);
    a.write(bytes);
    let mut b = DefaultHasher::new();
    b.write_u8(0x5A);
    b.write(bytes);
    b.write_u64(bytes.len() as u64);
    ((a.finish() as u128) << 64) | b.finish() as u128
}

#[derive(Debug)]
struct Error(String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl ser::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Error(msg.to_string())
    }
}

type R = Result<(), Error>;

impl ser::Serializer for &mut Writer {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> R {
        self.tag(T_BOOL);
        self.bytes.push(v as u8);
        Ok(())
    }
    fn serialize_i8(self, v: i8) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_i16(self, v: i16) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_i32(self, v: i32) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_i64(self, v: i64) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_u8(self, v: u8) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_u16(self, v: u16) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_u32(self, v: u32) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_u64(self, v: u64) -> R {
        if self.raw_u64 > 0 || !self.stamping {
            self.int(v as i128);
        } else {
            self.tag(T_STAMP);
            let pos = self.bytes.len();
            self.bytes.extend_from_slice(&[0; 8]);
            self.stamps.push((pos, v));
        }
        Ok(())
    }
    fn serialize_f32(self, v: f32) -> R {
        self.tag(T_FLOAT);
        self.bytes.extend_from_slice(&v.to_bits().to_le_bytes());
        Ok(())
    }
    fn serialize_f64(self, v: f64) -> R {
        self.tag(T_FLOAT);
        self.bytes.extend_from_slice(&v.to_bits().to_le_bytes());
        Ok(())
    }
    fn serialize_char(self, v: char) -> R {
        self.int(v as i128);
        Ok(())
    }
    fn serialize_str(self, v: &str) -> R {
        self.str(v);
        Ok(())
    }
    fn serialize_bytes(self, v: &[u8]) -> R {
        self.tag(T_BYTES);
        self.bytes
            .extend_from_slice(&(v.len() as u32).to_le_bytes());
        self.bytes.extend_from_slice(v);
        Ok(())
    }
    fn serialize_none(self) -> R {
        self.tag(T_NONE);
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> R {
        self.tag(T_SOME);
        value.serialize(self)
    }
    fn serialize_unit(self) -> R {
        self.tag(T_UNIT);
        Ok(())
    }
    fn serialize_unit_struct(self, _name: &'static str) -> R {
        self.tag(T_UNIT);
        Ok(())
    }
    fn serialize_unit_variant(self, _name: &'static str, index: u32, _variant: &'static str) -> R {
        self.tag(T_VARIANT);
        self.bytes.extend_from_slice(&index.to_le_bytes());
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, name: &'static str, value: &T) -> R {
        if name == "ObjectId" {
            let mut probe = IdProbe(None);
            value.serialize(&mut probe)?;
            if let Some(id) = probe.0 {
                self.tag(T_ID);
                let pos = self.bytes.len();
                self.bytes.extend_from_slice(&[0; 4]);
                self.ids.push((pos, id));
                return Ok(());
            }
        }
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        index: u32,
        variant: &'static str,
        value: &T,
    ) -> R {
        self.tag(T_VARIANT);
        self.bytes.extend_from_slice(&index.to_le_bytes());
        let was = std::mem::replace(&mut self.stamping, STAMPS.contains(&variant));
        let r = value.serialize(&mut *self);
        self.stamping = was;
        r
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<Self, Error> {
        self.tag(T_SEQ);
        Ok(self)
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self, Error> {
        self.tag(T_SEQ);
        Ok(self)
    }
    fn serialize_tuple_struct(self, _name: &'static str, _len: usize) -> Result<Self, Error> {
        self.tag(T_SEQ);
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self, Error> {
        self.tag(T_VARIANT);
        self.bytes.extend_from_slice(&index.to_le_bytes());
        self.tag(T_SEQ);
        Ok(self)
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Self, Error> {
        self.tag(T_MAP);
        Ok(self)
    }
    fn serialize_struct(self, name: &'static str, _len: usize) -> Result<Self, Error> {
        let _ = name;
        self.tag(T_STRUCT);
        self.depth += 1;
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        _name: &'static str,
        index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self, Error> {
        self.tag(T_VARIANT);
        self.bytes.extend_from_slice(&index.to_le_bytes());
        self.tag(T_STRUCT);
        self.depth += 1;
        Ok(self)
    }
}

/// Fields of `GameState` left out of the key.
const SKIPPED: [&str; 6] = [
    "log",
    "replacement_choices",
    "replacement_order",
    "next_object_id",
    "next_timestamp",
    "card_table",
];

impl ser::SerializeSeq for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.tag(T_END);
        Ok(())
    }
}
impl ser::SerializeTuple for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.tag(T_END);
        Ok(())
    }
}
impl ser::SerializeTupleStruct for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.tag(T_END);
        Ok(())
    }
}
impl ser::SerializeTupleVariant for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.tag(T_END);
        Ok(())
    }
}
impl ser::SerializeMap for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> R {
        key.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> R {
        value.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.tag(T_END);
        Ok(())
    }
}
impl ser::SerializeStruct for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, key: &'static str, value: &T) -> R {
        // Only the top-level GameState's own fields (depth 1) are filtered.
        if self.depth == 1 && self.raw_u64 == 0 && SKIPPED.contains(&key) {
            return Ok(());
        }
        let rng = self.depth == 1 && key == "rng";
        if rng {
            self.raw_u64 += 1;
        }
        let r = self.field(key, value);
        if rng {
            self.raw_u64 -= 1;
        }
        r
    }
    fn end(self) -> R {
        self.tag(T_END);
        self.depth -= 1;
        Ok(())
    }
}
impl ser::SerializeStructVariant for &mut Writer {
    type Ok = ();
    type Error = Error;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, key: &'static str, value: &T) -> R {
        self.field(key, value)
    }
    fn end(self) -> R {
        self.tag(T_END);
        self.depth -= 1;
        Ok(())
    }
}

macro_rules! unsupported {
    ($($f:ident($t:ty)),*) => {
        $(fn $f(self, _v: $t) -> R { Ok(()) })*
    };
}

/// Reads the length of a list (its `serialize_seq`), and nothing else.
struct LenProbe(Option<usize>);

impl ser::Serializer for &mut LenProbe {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = ser::Impossible<(), Error>;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = ser::Impossible<(), Error>;
    type SerializeStruct = ser::Impossible<(), Error>;
    type SerializeStructVariant = ser::Impossible<(), Error>;
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Error> {
        self.0 = len;
        Err(Error("length read".into()))
    }
    unsupported!(
        serialize_bool(bool),
        serialize_i8(i8),
        serialize_i16(i16),
        serialize_i32(i32),
        serialize_i64(i64),
        serialize_u8(u8),
        serialize_u16(u16),
        serialize_u32(u32),
        serialize_u64(u64),
        serialize_f32(f32),
        serialize_f64(f64),
        serialize_char(char),
        serialize_str(&str),
        serialize_bytes(&[u8])
    );
    fn serialize_none(self) -> R {
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, _value: &T) -> R {
        Ok(())
    }
    fn serialize_unit(self) -> R {
        Ok(())
    }
    fn serialize_unit_struct(self, _name: &'static str) -> R {
        Ok(())
    }
    fn serialize_unit_variant(self, _n: &'static str, _i: u32, _v: &'static str) -> R {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _n: &'static str, _v: &T) -> R {
        Ok(())
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _value: &T,
    ) -> R {
        Ok(())
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_tuple_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_tuple_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> {
        Err(Error("not a list".into()))
    }
    fn serialize_struct_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> {
        Err(Error("not a list".into()))
    }
}

/// Reads the u32 inside an `ObjectId`.
struct IdProbe(Option<u32>);

impl ser::Serializer for &mut IdProbe {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = ser::Impossible<(), Error>;
    type SerializeTuple = ser::Impossible<(), Error>;
    type SerializeTupleStruct = ser::Impossible<(), Error>;
    type SerializeTupleVariant = ser::Impossible<(), Error>;
    type SerializeMap = ser::Impossible<(), Error>;
    type SerializeStruct = ser::Impossible<(), Error>;
    type SerializeStructVariant = ser::Impossible<(), Error>;
    fn serialize_u32(self, v: u32) -> R {
        self.0 = Some(v);
        Ok(())
    }
    unsupported!(
        serialize_bool(bool),
        serialize_i8(i8),
        serialize_i16(i16),
        serialize_i32(i32),
        serialize_i64(i64),
        serialize_u8(u8),
        serialize_u16(u16),
        serialize_u64(u64),
        serialize_f32(f32),
        serialize_f64(f64),
        serialize_char(char),
        serialize_str(&str),
        serialize_bytes(&[u8])
    );
    fn serialize_none(self) -> R {
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, _value: &T) -> R {
        Ok(())
    }
    fn serialize_unit(self) -> R {
        Ok(())
    }
    fn serialize_unit_struct(self, _name: &'static str) -> R {
        Ok(())
    }
    fn serialize_unit_variant(self, _n: &'static str, _i: u32, _v: &'static str) -> R {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _n: &'static str, _v: &T) -> R {
        Ok(())
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _value: &T,
    ) -> R {
        Ok(())
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Error> {
        Err(Error("not an id".into()))
    }
    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> {
        Err(Error("not an id".into()))
    }
    fn serialize_tuple_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> {
        Err(Error("not an id".into()))
    }
    fn serialize_tuple_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> {
        Err(Error("not an id".into()))
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> {
        Err(Error("not an id".into()))
    }
    fn serialize_struct(
        self,
        _n: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> {
        Err(Error("not an id".into()))
    }
    fn serialize_struct_variant(
        self,
        _n: &'static str,
        _i: u32,
        _v: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> {
        Err(Error("not an id".into()))
    }
}
