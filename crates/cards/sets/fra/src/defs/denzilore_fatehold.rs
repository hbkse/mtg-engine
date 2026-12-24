use crate::helpers::*;
use crate::ids::DENZILORE_FATEHOLD;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Denzilore Fatehold: Flash Flying Whenever you scry or surveil, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DENZILORE_FATEHOLD,
        "Denzilore Fatehold",
        "{1}{W}{U}{U}",
        &["Elder", "Sphinx"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::scries(Who::You), Trigger::surveils(Who::You)]),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text(
            "Whenever you scry or surveil, put a +1/+1 counter on each creature you control.",
        ),
    )
}
