use crate::helpers::*;
use crate::ids::GUARDIAN_GLADEWALKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Guardian Gladewalker: Changeling
// When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_GLADEWALKER,
        "Guardian Gladewalker",
        "{1}{G}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
}
