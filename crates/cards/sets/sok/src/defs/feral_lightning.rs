use crate::helpers::*;
use crate::ids::FERAL_LIGHTNING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Feral Lightning: Create three 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FERAL_LIGHTNING, "Feral Lightning", "{3}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("sok", token_ids::ELEMENTAL_3_1_RED_HASTE), 3)
                .named("created"),
            at_next_end_step(Effect::exile(Objects::named("created"))),
        ]),
    )
}
