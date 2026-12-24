use crate::helpers::*;
use crate::ids::PITH_DRILLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Pith Driller: ({B/P} can be paid with either {B} or 2 life.)
// When this creature enters, put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PITH_DRILLER,
        "Pith Driller",
        "{4}{B/P}",
        &["Phyrexian", "Horror"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("When this creature enters, put a -1/-1 counter on target creature."),
    )
}
