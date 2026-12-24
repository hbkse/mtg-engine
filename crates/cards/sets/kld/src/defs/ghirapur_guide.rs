use crate::helpers::*;
use crate::ids::GHIRAPUR_GUIDE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghirapur Guide: {2}{G}: Target creature you control can't be blocked by creatures with power 2 or less this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHIRAPUR_GUIDE,
        "Ghirapur Guide",
        "{2}{G}",
        &["Elf", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::creature().you_control()],
            // Rule 509.1b: a blocking restriction.
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
            ),
        )
        .with_text("{2}{G}: Target creature you control can't be blocked by creatures with power 2 or less this turn."),
    )
}
