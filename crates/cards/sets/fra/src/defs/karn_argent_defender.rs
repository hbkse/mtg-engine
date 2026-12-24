use crate::ids::KARN_ARGENT_DEFENDER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Karn, Argent Defender: Artifacts and creatures entering the battlefield don't cause abilities to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARN_ARGENT_DEFENDER,
        "Karn, Argent Defender",
        "{2}",
        &["Golem"],
        1,
        3,
    )
    .also_type(Artifact)
    .legendary()
    .with_ability(Ability::Static(StaticAbility::entering_doesnt_trigger(
        ObjectFilter::permanent().any_type(&[Artifact, Creature]),
    )))
}
