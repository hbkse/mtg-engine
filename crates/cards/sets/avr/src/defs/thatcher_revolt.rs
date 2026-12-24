use crate::helpers::*;
use crate::ids::THATCHER_REVOLT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Thatcher Revolt: Create three 1/1 red Human creature tokens with haste. Sacrifice those tokens at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THATCHER_REVOLT, "Thatcher Revolt", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(
                token("avr", token_ids::HUMAN_1_1_RED).with_keywords(&[Keyword::Haste]),
                3,
            )
            .named("created"),
            // Rule 603.7c: the tokens this made, fixed when the delayed
            // trigger is created.
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ]),
    )
}
