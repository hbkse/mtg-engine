use crate::helpers::*;
use crate::ids::WORDS_OF_WORSHIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Words of Worship: {1}: The next time you would draw a card this turn, you gain 5 life instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORDS_OF_WORSHIP, "Words of Worship", "{2}{W}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            next_draw_becomes(Effect::gain_life(5)),
        )
        .with_text("{1}: The next time you would draw a card this turn, you gain 5 life instead."),
    )
}
