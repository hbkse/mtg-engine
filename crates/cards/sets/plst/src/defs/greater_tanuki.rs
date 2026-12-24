use crate::helpers::*;
use crate::ids::GREATER_TANUKI;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CardDestination;

// Greater Tanuki: Trample
// Channel — {2}{G}, Discard this card: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_TANUKI,
        "Greater Tanuki",
        "{4}{G}{G}",
        &["Dog"],
        6,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::DiscardThis],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("Channel — {2}{G}, Discard this card: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
