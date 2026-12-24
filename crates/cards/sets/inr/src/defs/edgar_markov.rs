use crate::helpers::*;
use crate::ids::EDGAR_MARKOV;
use crate::token_ids::VAMPIRE_1_1_BLACK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Edgar Markov: Eminence — Whenever you cast another Vampire spell, if Edgar is in the command zone or on the battlefield, create a 1/1 black Vampire creature token.
// First strike, haste
// Whenever Edgar attacks, put a +1/+1 counter on each Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDGAR_MARKOV,
        "Edgar Markov",
        "{3}{R}{W}{B}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::eminence(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Vampire").other()),
            vec![],
            Effect::create_tokens(token("c17", VAMPIRE_1_1_BLACK), 1),
        )
        .with_text("Eminence — Whenever you cast another Vampire spell, if Edgar is in the command zone or on the battlefield, create a 1/1 black Vampire creature token."),
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(
        Ability::when_attacks(put_counters(
            Objects::Matching(of_type("Vampire").you_control()),
            CounterKind::PlusOnePlusOne,
            1,
        ))
        .with_text("Whenever Edgar attacks, put a +1/+1 counter on each Vampire you control."),
    )
}
