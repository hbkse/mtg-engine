use crate::helpers::*;
use crate::ids::FONT_OF_VIGOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Font of Vigor: {2}{W}, Sacrifice this enchantment: You gain 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FONT_OF_VIGOR, "Font of Vigor", "{1}{W}").with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::gain_life(7),
        )
        .with_text("{2}{W}, Sacrifice this enchantment: You gain 7 life."),
    )
}
