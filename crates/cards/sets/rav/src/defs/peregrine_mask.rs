use crate::ids::PEREGRINE_MASK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Peregrine Mask: Equipped creature has defender, flying, and first strike.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PEREGRINE_MASK, "Peregrine Mask", "{1}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Defender))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
}
