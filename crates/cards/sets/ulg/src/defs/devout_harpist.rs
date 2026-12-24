use crate::ids::DEVOUT_HARPIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devout Harpist: {T}: Destroy target Aura attached to a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEVOUT_HARPIST, "Devout Harpist", "{W}", &["Human"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .attached_to(ObjectFilter::creature()),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{T}: Destroy target Aura attached to a creature."),
        )
}
