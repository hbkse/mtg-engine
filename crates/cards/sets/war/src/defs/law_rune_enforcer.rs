use crate::helpers::*;
use crate::ids::LAW_RUNE_ENFORCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Law-Rune Enforcer: {1}, {T}: Tap target creature with mana value 2 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAW_RUNE_ENFORCER,
        "Law-Rune Enforcer",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().min_mana_value(2),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Tap target creature with mana value 2 or greater."),
    )
}
