use crate::helpers::*;
use crate::ids::WHIRLWIND_OF_THOUGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Whirlwind of Thought: Whenever you cast a noncreature spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WHIRLWIND_OF_THOUGHT, "Whirlwind of Thought", "{1}{U}{R}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a noncreature spell, draw a card."),
        )
}
