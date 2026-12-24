use crate::helpers::*;
use crate::ids::ORAZCA_PUZZLE_DOOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Orazca Puzzle-Door: {1}, {T}, Sacrifice this artifact: Look at the top two cards of your library. Put one of those cards into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORAZCA_PUZZLE_DOOR, "Orazca Puzzle-Door", "{U}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("{1}, {T}, Sacrifice this artifact: Look at the top two cards of your library. Put one of those cards into your hand and the other into your graveyard."),
    )
}
