use crate::helpers::*;
use crate::ids::WILD_WANDERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Wild Wanderer: When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILD_WANDERER,
        "Wild Wanderer",
        "{3}{G}",
        &["Elf", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
