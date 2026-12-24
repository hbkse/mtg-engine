use crate::helpers::*;
use crate::ids::ROOTWATER_MYSTIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Rootwater Mystic: {1}{U}: Look at the top card of target player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWATER_MYSTIC,
        "Rootwater Mystic",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::player()],
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                },
                player: PlayerRef::Controller,
            },
        )
        .with_text("{1}{U}: Look at the top card of target player's library."),
    )
}
