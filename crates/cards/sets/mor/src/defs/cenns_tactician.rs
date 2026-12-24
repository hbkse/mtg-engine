use crate::helpers::*;
use crate::ids::CENNS_TACTICIAN;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cenn's Tactician: {W}, {T}: Put a +1/+1 counter on target Soldier creature.
// Each creature you control with a +1/+1 counter on it can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENNS_TACTICIAN,
        "Cenn's Tactician",
        "{W}",
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Soldier"),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Put a +1/+1 counter on target Soldier creature."),
    )
    // Rule 509.1a: cumulative with each Tactician you control.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        restriction: Restriction::block_additional(1),
    }))
}
