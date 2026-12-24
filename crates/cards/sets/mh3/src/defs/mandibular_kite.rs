use crate::helpers::*;
use crate::ids::MANDIBULAR_KITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mandibular Kite: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1 and has flying.
// Equip {3}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MANDIBULAR_KITE, "Mandibular Kite", "{W}", "{3}{W}")
        .with_ability(Ability::living_weapon(token(
            "mh3",
            token_ids::PHYREXIAN_GERM,
        )))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
