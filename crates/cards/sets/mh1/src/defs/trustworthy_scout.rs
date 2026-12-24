use crate::helpers::*;
use crate::ids::TRUSTWORTHY_SCOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trustworthy Scout: {1}{W}, Exile this card from your graveyard: Search your library for a card named Trustworthy Scout, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUSTWORTHY_SCOUT,
        "Trustworthy Scout",
        "{1}{W}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{1}{W}"), Cost::ExileThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Trustworthy Scout"),
                1,
                CardDestination::Hand,
            ),
            false,
        )
        .with_text("{1}{W}, Exile this card from your graveyard: Search your library for a card named Trustworthy Scout, reveal it, put it into your hand, then shuffle."),
    )
}
