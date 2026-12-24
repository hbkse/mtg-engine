use crate::ids::RECONSTRUCTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reconstruction: Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECONSTRUCTION, "Reconstruction", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
