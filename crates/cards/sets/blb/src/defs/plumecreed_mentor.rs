use crate::helpers::*;
use crate::ids::PLUMECREED_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Plumecreed Mentor: Flying
// Whenever this creature or another creature you control with flying enters, put a +1/+1 counter on target creature you control without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLUMECREED_MENTOR,
        "Plumecreed Mentor",
        "{1}{W}{U}",
        &["Bird", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // "With flying" qualifies only "another creature".
            Trigger::enters(creatures_you_control().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().with(Predicate::Keyword(Keyword::Flying)),
            ])),
            vec![TargetSpec::object(
                creatures_you_control().with(Predicate::Not(Box::new(Predicate::Keyword(
                    Keyword::Flying,
                )))),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever this creature or another creature you control with flying enters, put a +1/+1 counter on target creature you control without flying."),
    )
}
