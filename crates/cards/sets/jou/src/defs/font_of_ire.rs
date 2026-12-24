use crate::helpers::*;
use crate::ids::FONT_OF_IRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Font of Ire: {3}{R}, Sacrifice this enchantment: It deals 5 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FONT_OF_IRE, "Font of Ire", "{1}{R}").with_ability(
        Ability::activated(
            vec![mana("{3}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(5, 0),
        )
        .with_text("{3}{R}, Sacrifice this enchantment: It deals 5 damage to target player or planeswalker."),
    )
}
