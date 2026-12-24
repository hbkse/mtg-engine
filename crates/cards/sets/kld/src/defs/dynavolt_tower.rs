use crate::helpers::*;
use crate::ids::DYNAVOLT_TOWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dynavolt Tower: Whenever you cast an instant or sorcery spell, you get {E}{E} (two energy counters).
// {T}, Pay {E}{E}{E}{E}{E}: This artifact deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DYNAVOLT_TOWER, "Dynavolt Tower", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, instant_or_sorcery_spell()),
                vec![],
                Effect::energy(PlayerRef::Controller, 2),
            )
            .with_text("Whenever you cast an instant or sorcery spell, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(5)],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{T}, Pay {E}{E}{E}{E}{E}: This artifact deals 3 damage to any target."),
        )
}
