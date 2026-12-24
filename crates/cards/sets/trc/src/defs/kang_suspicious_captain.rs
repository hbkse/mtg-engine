use crate::helpers::*;
use crate::ids::KANG_SUSPICIOUS_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Kang, Suspicious Captain: When Kang enters, choose target creature an opponent controls. Kang and that creature are goaded for as long as you control Kang. (They attack each combat if able and attack a player other than you if able.)
// Whenever one or more goaded creatures attack, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KANG_SUSPICIOUS_CAPTAIN,
        "Kang, Suspicious Captain",
        "{3}{R}",
        &["Klingon", "Warrior", "Officer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            // Rule 611.2b: it never starts if you no longer control Kang.
            Effect::goaded_for(
                Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                ])),
                |goaded| Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(goaded),
                },
            ),
        )
        .with_text("When Kang enters, choose target creature an opponent controls. Kang and that creature are goaded for as long as you control Kang."),
    )
    .with_ability(
        Ability::triggered(
            // Whoever attacks with them.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(ObjectFilter::creature().goaded(true)),
            ),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Whenever one or more goaded creatures attack, put a +1/+1 counter on target creature you control."),
    )
}
