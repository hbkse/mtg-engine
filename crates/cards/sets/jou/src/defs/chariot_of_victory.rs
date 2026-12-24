use crate::ids::CHARIOT_OF_VICTORY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Chariot of Victory: Equipped creature has first strike, trample, and haste.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CHARIOT_OF_VICTORY, "Chariot of Victory", "{3}", "{1}")
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
