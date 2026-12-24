use crate::helpers::*;
use crate::ids::WAKANDAN_ROYAL_GUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wakandan Royal Guard: Vigilance
// When this creature enters, put a +1/+1 counter on target creature. If that creature is another Hero, put two +1/+1 counters on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKANDAN_ROYAL_GUARD,
        "Wakandan Royal Guard",
        "{4}{G}",
        &["Human", "Soldier", "Hero"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().subtype("Hero").other(),
                },
                plus_one(Objects::Target(0), 2),
                plus_one(Objects::Target(0), 1),
            ),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature. If that creature is another Hero, put two +1/+1 counters on it instead."),
    )
}
