use crate::helpers::*;
use crate::ids::WORDS_OF_WAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Words of War: {1}: The next time you would draw a card this turn, this enchantment deals 2 damage to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORDS_OF_WAR, "Words of War", "{2}{R}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::any_target()],
            next_draw_becomes(Effect::damage(2, 0)),
        )
        .with_text("{1}: The next time you would draw a card this turn, this enchantment deals 2 damage to any target instead."),
    )
}
