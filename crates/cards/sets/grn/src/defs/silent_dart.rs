use crate::helpers::*;
use crate::ids::SILENT_DART;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Silent Dart: {4}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SILENT_DART, "Silent Dart", "{1}").with_ability(
        // The sacrificed dart is the source, as it last existed (rule 113.7a).
        Ability::activated(
            vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(3, 0),
        )
        .with_text("{4}, {T}, Sacrifice this artifact: It deals 3 damage to target creature."),
    )
}
