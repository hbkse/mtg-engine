use crate::helpers::*;
use crate::ids::TITANS_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Titans' Vanguard: Devoid (This card has no color.)
// When you cast this spell and whenever this creature attacks, put a +1/+1 counter on each colorless creature you control.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANS_VANGUARD,
        "Titans' Vanguard",
        "{3}{R}{G}",
        &["Eldrazi"],
        5,
        5,
    )
    .devoid()
    .with_ability(
        // Rule 113.6k: the cast part works on the stack.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::you_cast_this_spell(),
                Trigger::this_attacks(),
            ]),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control().colorless())),
        )
        .with_text("When you cast this spell and whenever this creature attacks, put a +1/+1 counter on each colorless creature you control."),
    )
    .with_keywords(&[Keyword::Trample])
}
