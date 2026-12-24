use crate::helpers::*;
use crate::ids::HUNTING_MOA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hunting Moa: Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters or dies, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTING_MOA,
        "Hunting Moa",
        "{2}{G}",
        &["Bird", "Beast"],
        3,
        2,
    )
    .with_ability(Ability::echo("{2}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::dies(ObjectFilter::attached_self()),
            ]),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When this creature enters or dies, put a +1/+1 counter on target creature."),
    )
}
