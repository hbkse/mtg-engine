use crate::ids::SHATTERING_SPREE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shattering Spree: Replicate {R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTERING_SPREE, "Shattering Spree", "{R}")
        .with_ability(Ability::replicate("{R}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
