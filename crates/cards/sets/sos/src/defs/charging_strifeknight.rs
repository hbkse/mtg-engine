use crate::ids::CHARGING_STRIFEKNIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Charging Strifeknight: Haste
// {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_STRIFEKNIGHT,
        "Charging Strifeknight",
        "{2}{R}",
        &["Spirit", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
}
