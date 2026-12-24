use crate::ids::VETERAN_EXPLORER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Veteran Explorer: When this creature dies, each player may search their library for up to two basic land cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_EXPLORER,
        "Veteran Explorer",
        "{G}",
        &["Human", "Soldier", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::each_player_may_find(
            PlayerRef::EachPlayer,
            None,
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                2,
                CardDestination::Battlefield,
            ),
        ))
        .with_text("When this creature dies, each player may search their library for up to two basic land cards, put them onto the battlefield, then shuffle."),
    )
}
