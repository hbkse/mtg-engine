use crate::helpers::*;
use crate::ids::OAKA_TRAVELING_MERCHANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// O'aka, Traveling Merchant: {T}, Remove a counter from a nonland permanent you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKA_TRAVELING_MERCHANT,
        "O'aka, Traveling Merchant",
        "{1}{U}",
        &["Human", "Citizen"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::remove_counters_from(nonland_permanent().you_control(), None, 1),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Remove a counter from a nonland permanent you control: Draw a card."),
    )
}
