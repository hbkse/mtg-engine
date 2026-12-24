use crate::helpers::*;
use crate::ids::MELKOTIAN_ADJUDICATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Melkotian Adjudicator: Flying, vigilance
// Whenever you face a dilemma, put a +1/+1 counter on this creature. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELKOTIAN_ADJUDICATOR,
        "Melkotian Adjudicator",
        "{2}{U}",
        &["Melkotian", "Advisor"],
        2,
        1,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        // Rule 700.17.
        Ability::triggered(
            Trigger::faces_dilemma(Who::You),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you face a dilemma, put a +1/+1 counter on this creature."),
    )
}
