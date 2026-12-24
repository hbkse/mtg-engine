//! Party (rules 700.8, 700.8a, 700.8b, 700.8c: up to one each of Cleric,
//! Rogue, Warrior and Wizard; a full party is four).
//!
//! How it's built: "the number of creatures in your party" is
//! `Amount::Aggregate { over: <creatures you control>, what:
//! Aggregate::PartySize }` (the cards crate's `party_size()` helper), and
//! "a full party" is that amount being at least 4. The count reads each
//! creature's subtypes through the layers, so a changeling (702.73a) or a
//! creature that "is also a Cleric, Rogue, Warrior, and Wizard" (604.3)
//! fills whichever slot is free.

use crate::card::CardDefinition;

/// Rule 700.8: the party's slots.
const SLOTS: [&str; 4] = ["Cleric", "Rogue", "Warrior", "Wizard"];

/// The party slots a creature could fill: bit `i` for `SLOTS[i]`.
pub(crate) fn party_slots(card: &CardDefinition) -> u8 {
    SLOTS
        .iter()
        .enumerate()
        .filter(|(_, t)| card.has_subtype(t))
        .fold(0, |m, (i, _)| m | (1 << i))
}

/// Rules 700.8a-b: the most creatures (given by the slots each could
/// fill) that each fill a different slot, each creature filling only one:
/// the largest set of slots `S` for which every subset `T` of it has at
/// least `|T|` creatures that could fill one of `T`'s slots (Hall's
/// condition for a matching saturating `S`).
pub(crate) fn party_size(creatures: &[u8]) -> i32 {
    let saturable = |set: u8| {
        (1..=set)
            .filter(|t| t & set == *t)
            .all(|t| creatures.iter().filter(|m| *m & t != 0).count() >= t.count_ones() as usize)
    };
    (0u8..16)
        .filter(|set| saturable(*set))
        .map(|set| set.count_ones() as i32)
        .max()
        .unwrap_or(0)
}
