use crate::ids::GENERAL_JARKELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// General Jarkeld: {T}: Choose two target blocked attacking creatures. If each of those creatures could be blocked by all creatures that the other is blocked by, each creature that's blocking exactly one of those attacking creatures stops blocking it and is blocking the other attacking creature. Activate only during the declare blockers step.
pub fn card() -> CardDefinition {
    let blocked = || {
        TargetSpec::object(
            ObjectFilter::creature()
                .attacking()
                .with(Predicate::Blocked),
        )
    };
    CardDefinition::creature(GENERAL_JARKELD, "General Jarkeld", "{3}{W}", &["Human", "Soldier"], 1,
2).legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 602.5b.
            condition: Some(Condition::DuringStep(mtg_engine_core::turn::Step::DeclareBlockers)),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![blocked(), blocked()],
                Effect::ExchangeBlocks(Objects::EachTarget),
            )
        })
        .with_text("{T}: Choose two target blocked attacking creatures. If each of those creatures could be blocked by all creatures that the other is blocked by, each creature that's blocking exactly one of those attacking creatures stops blocking it and is blocking the other attacking creature. Activate only during the declare blockers step."),
    )
}
