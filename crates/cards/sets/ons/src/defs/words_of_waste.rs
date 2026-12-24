use crate::helpers::*;
use crate::ids::WORDS_OF_WASTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Words of Waste: {1}: The next time you would draw a card this turn, each opponent discards a card instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORDS_OF_WASTE, "Words of Waste", "{2}{B}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            next_draw_becomes(discard_for(1, PlayerRef::EachOpponent)),
        )
        .with_text("{1}: The next time you would draw a card this turn, each opponent discards a card instead."),
    )
}
