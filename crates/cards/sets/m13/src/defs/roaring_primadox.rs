use crate::helpers::*;
use crate::ids::ROARING_PRIMADOX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Roaring Primadox: At the beginning of your upkeep, return a creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROARING_PRIMADOX,
        "Roaring Primadox",
        "{3}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Not targeted: the creature is chosen as it resolves.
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
