use crate::helpers::*;
use crate::ids::SPOREBACK_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sporeback Troll: Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// {1}{G}: Regenerate target creature with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOREBACK_TROLL,
        "Sporeback Troll",
        "{3}{G}",
        &["Troll", "Mutant"],
        0,
        0,
    )
    .graft(2)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}{G}: Regenerate target creature with a +1/+1 counter on it."),
    )
}
