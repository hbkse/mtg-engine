use crate::ids::AGRUS_KOS_SPIRIT_OF_JUSTICE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agrus Kos, Spirit of Justice: Double strike, vigilance
// Whenever Agrus Kos enters or attacks, choose up to one target creature. If it's suspected, exile it. Otherwise, suspect it. (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGRUS_KOS_SPIRIT_OF_JUSTICE,
        "Agrus Kos, Spirit of Justice",
        "{2}{R}{W}",
        &["Spirit", "Detective"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().optional()],
            // Rule 701.60a: judged as it resolves.
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().suspected(true),
                },
                Effect::exile(Objects::Target(0)),
                Effect::suspect(Objects::Target(0)),
            ),
        )
        .with_text("Whenever Agrus Kos enters or attacks, choose up to one target creature. If it's suspected, exile it. Otherwise, suspect it."),
    )
}
