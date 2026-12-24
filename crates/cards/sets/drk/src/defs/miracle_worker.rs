use crate::ids::MIRACLE_WORKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Miracle Worker: {T}: Destroy target Aura attached to a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRACLE_WORKER,
        "Miracle Worker",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::creature().you_control()),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target Aura attached to a creature you control."),
    )
}
