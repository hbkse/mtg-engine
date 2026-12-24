use crate::helpers::*;
use crate::ids::FONT_OF_FORTUNES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Font of Fortunes: {1}{U}, Sacrifice this enchantment: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FONT_OF_FORTUNES, "Font of Fortunes", "{1}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(2),
        )
        .with_text("{1}{U}, Sacrifice this enchantment: Draw two cards."),
    )
}
