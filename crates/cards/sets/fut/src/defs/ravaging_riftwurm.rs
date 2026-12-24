use crate::ids::RAVAGING_RIFTWURM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ravaging Riftwurm: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// If this creature was kicked, it enters with three additional time counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVAGING_RIFTWURM,
        "Ravaging Riftwurm",
        "{1}{G}{G}",
        &["Wurm"],
        6,
        6,
    )
    .with_ability(Ability::kicker("{4}"))
    .vanishing(Some(2))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::time(),
        count: Amount::Fixed(3),
        condition: Some(Condition::Kicked),
    }))
}
