use crate::ids::GLACIAL_RAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Glacial Ray: Glacial Ray deals 2 damage to any target.
// Splice onto Arcane {1}{R}
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLACIAL_RAY, "Glacial Ray", "{1}{R}")
        .with_subtypes(&["Arcane"])
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(Ability::splice_onto_arcane("{1}{R}"))
}
