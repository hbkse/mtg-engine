use crate::ids::VIRIDIAN_CLAW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Viridian Claw: Equipped creature gets +1/+0 and has first strike.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VIRIDIAN_CLAW, "Viridian Claw", "{2}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
}
