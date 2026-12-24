use crate::ids::NOBLE_BENEFACTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Noble Benefactor: When this creature dies, each player may search their library for a card and put that card into their hand. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOBLE_BENEFACTOR,
        "Noble Benefactor",
        "{2}{U}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::each_player_may_find(
            PlayerRef::EachPlayer,
            None,
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        ))
        .with_text("When this creature dies, each player may search their library for a card and put that card into their hand. Then each player who searched their library this way shuffles."),
    )
}
