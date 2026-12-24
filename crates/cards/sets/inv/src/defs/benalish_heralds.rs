use crate::helpers::*;
use crate::ids::BENALISH_HERALDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Benalish Heralds: {3}{U}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_HERALDS,
        "Benalish Heralds",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{U}"), Cost::Tap], vec![], Effect::draw(1))
            .with_text("{3}{U}, {T}: Draw a card."),
    )
}
