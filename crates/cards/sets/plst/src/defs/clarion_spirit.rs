use crate::helpers::*;
use crate::ids::CLARION_SPIRIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Clarion Spirit: Whenever you cast your second spell each turn, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLARION_SPIRIT, "Clarion Spirit", "{1}{W}", &["Spirit"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![],
                Effect::create_tokens(token("khm", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("Whenever you cast your second spell each turn, create a 1/1 white Spirit creature token with flying."),
        )
}
