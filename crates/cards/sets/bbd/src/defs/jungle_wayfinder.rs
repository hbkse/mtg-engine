use crate::ids::JUNGLE_WAYFINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Jungle Wayfinder: When this creature enters, each player may search their library for a basic land card, reveal it, put it into their hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNGLE_WAYFINDER,
        "Jungle Wayfinder",
        "{2}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::each_player_may_find(
            PlayerRef::EachPlayer,
            None,
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Hand,
            ),
        ))
        .with_text("When this creature enters, each player may search their library for a basic land card, reveal it, put it into their hand, then shuffle."),
    )
}
