use crate::helpers::*;
use crate::ids::FRUITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fruition: You gain 1 life for each Forest on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRUITION, "Fruition", "{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(ObjectFilter::permanent().subtype("Forest")),
        },
    )
}
