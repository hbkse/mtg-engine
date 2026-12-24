use crate::helpers::*;
use crate::ids::WINGBLADE_DISCIPLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wingblade Disciple: Flying
// Flurry — Whenever you cast your second spell each turn, create a 1/1 white Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGBLADE_DISCIPLE,
        "Wingblade Disciple",
        "{2}{U}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::create_tokens(token("tdm", token_ids::BIRD_1_1_WHITE), 1),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, create a 1/1 white Bird creature token with flying."),
    )
}
