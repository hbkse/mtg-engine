use crate::helpers::*;
use crate::ids::THOUGHTPICKER_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thoughtpicker Witch: {1}, Sacrifice a creature: Look at the top two cards of target opponent's library, then exile one of them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTPICKER_WITCH,
        "Thoughtpicker Witch",
        "{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 2,
                },
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{1}, Sacrifice a creature: Look at the top two cards of target opponent's library, then exile one of them."),
    )
}
