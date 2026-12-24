use crate::ids::SPELLBOOK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Spellbook: You have no maximum hand size.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPELLBOOK, "Spellbook", "{0}")
        .with_subtypes(&["Book"])
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
}
