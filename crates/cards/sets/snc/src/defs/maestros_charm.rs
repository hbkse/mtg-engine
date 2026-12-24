use crate::helpers::*;
use crate::ids::MAESTROS_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maestros Charm: Choose one —
// • Look at the top five cards of your library. Put one of those cards into your hand and the rest into your graveyard.
// • Each opponent loses 3 life and you gain 3 life.
// • Maestros Charm deals 5 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAESTROS_CHARM, "Maestros Charm", "{U}{B}{R}").modal(vec![
        (
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ),
        (vec![], drain(3)),
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(5, 0),
        ),
    ])
}
