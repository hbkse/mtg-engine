use crate::helpers::*;
use crate::ids::DRAGONSTORM_FORECASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dragonstorm Forecaster: {2}, {T}: Search your library for a card named Dragonstorm Globe or Boulderborn Dragon, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONSTORM_FORECASTER,
        "Dragonstorm Forecaster",
        "{U}",
        &["Human", "Scout"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().named("Dragonstorm Globe"),
                    ObjectFilter::card_in_library().named("Boulderborn Dragon"),
                ]),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("{2}, {T}: Search your library for a card named Dragonstorm Globe or Boulderborn Dragon, reveal it, put it into your hand, then shuffle."),
    )
}
