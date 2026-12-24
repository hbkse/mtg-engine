use crate::helpers::*;
use crate::ids::GREENSEEKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Greenseeker: {G}, {T}, Discard a card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENSEEKER,
        "Greenseeker",
        "{G}",
        &["Elf", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{G}")), Cost::Tap, Cost::DiscardCard],
            vec![],
            search_basic_lands(1, CardDestination::Hand),
        )
        .with_text("{G}, {T}, Discard a card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
