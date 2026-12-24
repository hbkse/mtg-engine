use crate::helpers::*;
use crate::ids::FLAME_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Flame Elemental: {R}, {T}, Sacrifice this creature: It deals damage equal to its power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAME_ELEMENTAL,
        "Flame Elemental",
        "{2}{R}{R}",
        &["Elemental"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            deals_its(Objects::This, DamageTo::Target(0), Quantity::Power),
        )
        .with_text("{R}, {T}, Sacrifice this creature: It deals damage equal to its power to target creature."),
    )
}
