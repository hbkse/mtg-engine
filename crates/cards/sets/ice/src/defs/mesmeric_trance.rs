use crate::helpers::*;
use crate::ids::MESMERIC_TRANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mesmeric Trance: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {U}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MESMERIC_TRANCE, "Mesmeric Trance", "{1}{U}{U}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{U}, Discard a card: Draw a card."),
        )
}
