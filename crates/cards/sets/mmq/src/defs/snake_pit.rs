use crate::helpers::*;
use crate::ids::SNAKE_PIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Snake Pit: Whenever an opponent casts a blue or black spell, you may create a 1/1 green Snake creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SNAKE_PIT, "Snake Pit", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell().color(Color::Blue).color(Color::Black),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("mmq", token_ids::SNAKE_1_1_GREEN),
                        1,
                    )),
                },
            )
            .with_text("Whenever an opponent casts a blue or black spell, you may create a 1/1 green Snake creature token."),
        )
}
