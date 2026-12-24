use crate::helpers::*;
use crate::ids::FABLE_OF_WOLF_AND_OWL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Fable of Wolf and Owl: Whenever you cast a green spell, you may create a 2/2 green Wolf creature token.
// Whenever you cast a blue spell, you may create a 1/1 blue Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FABLE_OF_WOLF_AND_OWL, "Fable of Wolf and Owl", "{3}{G/U}{G/U}{G/U}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Green)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("eve", token_ids::WOLF_2_2_GREEN),
                        1,
                    )),
                },
            )
            .with_text("Whenever you cast a green spell, you may create a 2/2 green Wolf creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Blue)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("eve", token_ids::BIRD_1_1_BLUE_FLYING),
                        1,
                    )),
                },
            )
            .with_text("Whenever you cast a blue spell, you may create a 1/1 blue Bird creature token with flying."),
        )
}
