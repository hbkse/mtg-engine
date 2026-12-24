use crate::ids::BLOODPYRE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bloodpyre Elemental: Sacrifice this creature: It deals 4 damage to target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODPYRE_ELEMENTAL,
        "Bloodpyre Elemental",
        "{4}{R}",
        &["Elemental"],
        4,
        1,
    )
    .with_ability(
        // Rule 608.2h: the source is the sacrificed creature (last known).
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .activate_only_as_sorcery()
        .with_text("Sacrifice this creature: It deals 4 damage to target creature. Activate only as a sorcery."),
    )
}
