use crate::helpers::*;
use crate::ids::BETA_RAY_BILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Beta Ray Bill: Valiant — Whenever Beta Ray Bill becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on him and up to one target God you control.
pub fn card() -> CardDefinition {
    let god = ObjectFilter::permanent().subtype("God").you_control();
    CardDefinition::creature(
        BETA_RAY_BILL,
        "Beta Ray Bill",
        "{2}{G/W}",
        &["Alien", "Warrior", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(valiant(
        vec![TargetSpec::object(god).optional()],
        // One instruction puts both counters.
        plus_one_counter_on(Objects::Matching(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent().with(Predicate::IsTarget(0)),
        ]))),
        "Valiant — Whenever Beta Ray Bill becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on him and up to one target God you control.",
    ))
}
