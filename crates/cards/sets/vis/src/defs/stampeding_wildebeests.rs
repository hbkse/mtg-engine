use crate::helpers::*;
use crate::ids::STAMPEDING_WILDEBEESTS;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Stampeding Wildebeests: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// At the beginning of your upkeep, return a green creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAMPEDING_WILDEBEESTS,
        "Stampeding Wildebeests",
        "{2}{G}{G}",
        &["Antelope", "Beast"],
        5,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // Not targeted: the green creature is chosen as it resolves.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    creatures_you_control().color(Color::Green),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("At the beginning of your upkeep, return a green creature you control to its owner's hand."),
    )
}
