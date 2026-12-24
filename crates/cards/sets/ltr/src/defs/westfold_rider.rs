use crate::helpers::*;
use crate::ids::WESTFOLD_RIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Westfold Rider: Sacrifice this creature: Destroy target artifact or enchantment. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WESTFOLD_RIDER, "Westfold Rider", "{1}{W}", &["Human", "Knight"], 3, 1).with_ability(
    Ability::activated_sorcery(
        vec![Cost::SacrificeThis],
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::Destroy(Objects::Target(0)),
    )
    .with_text("Sacrifice this creature: Destroy target artifact or enchantment. Activate only as a sorcery."),
)
}
