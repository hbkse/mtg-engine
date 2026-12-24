use crate::ids::CHARGING_BINOX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Charging Binox: Assist (Another player can pay up to {7} of this spell's cost.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARGING_BINOX, "Charging Binox", "{7}{G}", &["Beast"], 7, 5)
        .with_ability(Ability::assist())
        .with_keywords(&[Keyword::Trample])
}
