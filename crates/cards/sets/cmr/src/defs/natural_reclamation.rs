use crate::helpers::*;
use crate::ids::NATURAL_RECLAMATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Natural Reclamation: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_RECLAMATION, "Natural Reclamation", "{4}{G}")
        .with_ability(Ability::cascade())
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
}
