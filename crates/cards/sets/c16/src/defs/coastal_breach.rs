use crate::helpers::*;
use crate::ids::COASTAL_BREACH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Coastal Breach: Undaunted (This spell costs {1} less to cast for each opponent.)
// Return all nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COASTAL_BREACH, "Coastal Breach", "{6}{U}")
        .with_ability(Ability::undaunted())
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(nonland_permanent())),
        )
}
