use crate::ids::SILENT_ARBITER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Silent Arbiter: No more than one creature can attack each combat.
// No more than one creature can block each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_ARBITER,
        "Silent Arbiter",
        "{4}",
        &["Construct"],
        1,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::MaxAttackersEachCombat {
        n: 1,
        defending: None,
    }))
    .with_ability(Ability::Static(StaticAbility::MaxBlockersEachCombat {
        n: 1,
    }))
}
