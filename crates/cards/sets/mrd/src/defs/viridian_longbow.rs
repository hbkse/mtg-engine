use crate::helpers::*;
use crate::ids::VIRIDIAN_LONGBOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Viridian Longbow: Equipped creature has "{T}: This creature deals 1 damage to any target."
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VIRIDIAN_LONGBOW, "Viridian Longbow", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{3}"))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, DamageTo::Target(0)),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        ))
}
