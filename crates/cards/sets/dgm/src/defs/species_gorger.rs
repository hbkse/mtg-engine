use crate::helpers::*;
use crate::ids::SPECIES_GORGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Species Gorger: At the beginning of your upkeep, return a creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECIES_GORGER,
        "Species Gorger",
        "{3}{G}{U}",
        &["Frog", "Beast"],
        6,
        6,
    )
    .with_ability(
        // Not targeted: the creature is chosen as the ability resolves.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                    .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text(
            "At the beginning of your upkeep, return a creature you control to its owner's hand.",
        ),
    )
}
