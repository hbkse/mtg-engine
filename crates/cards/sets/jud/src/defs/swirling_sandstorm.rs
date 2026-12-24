use crate::helpers::*;
use crate::ids::SWIRLING_SANDSTORM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::ObjectFilter;

// Swirling Sandstorm: Threshold — Swirling Sandstorm deals 5 damage to each creature without flying if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWIRLING_SANDSTORM, "Swirling Sandstorm", "{3}{R}").spell(
        vec![],
        Effect::when(
            threshold(),
            Effect::damage(
                5,
                DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
            ),
        ),
    )
}
