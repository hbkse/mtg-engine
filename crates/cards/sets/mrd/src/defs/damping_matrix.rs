use crate::helpers::*;
use crate::ids::DAMPING_MATRIX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;

// Damping Matrix: Activated abilities of artifacts and creatures can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DAMPING_MATRIX, "Damping Matrix", "{3}").with_ability(Ability::Static(
        StaticAbility::cant_be_activated(artifact_or_creature()).except_mana_abilities(),
    ))
}
