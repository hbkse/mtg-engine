//! Identifiers for players and game objects.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Identifies a player. Players are numbered in turn order starting at 0.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct PlayerId(pub u8);

/// Identifies a game object (rule 109.1).
///
/// Per rule 400.7, an object that moves from one zone to another becomes a
/// *new* object with no memory of its previous existence, so it receives a
/// fresh `ObjectId`. Clients must not assume an id survives a zone change.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct ObjectId(pub u32);

impl ObjectId {
    /// No object: ids are given out from 1, so this one never names an
    /// object. It is the source of an ability that has none (rule 702.179d:
    /// the inherent ability of a player's speed), so looking its source up
    /// finds nothing.
    pub const NONE: ObjectId = ObjectId(0);
}

impl fmt::Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "P{}", self.0)
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}
