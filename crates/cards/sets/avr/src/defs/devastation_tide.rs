use crate::helpers::*;
use crate::ids::DEVASTATION_TIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Devastation Tide: Return all nonland permanents to their owners' hands.
// Miracle {1}{U} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVASTATION_TIDE, "Devastation Tide", "{3}{U}{U}")
        .with_ability(Ability::miracle("{1}{U}"))
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(nonland_permanent())),
        )
}
