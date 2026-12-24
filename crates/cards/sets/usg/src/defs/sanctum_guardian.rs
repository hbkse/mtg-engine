use crate::ids::SANCTUM_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sanctum Guardian: Sacrifice this creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_GUARDIAN,
        "Sanctum Guardian",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .from_chosen_source(ObjectFilter::permanent()),
        )
        .with_text("Sacrifice this creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage."),
    )
}
