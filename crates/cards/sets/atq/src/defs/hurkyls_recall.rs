use crate::ids::HURKYLS_RECALL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Hurkyl's Recall: Return all artifacts target player owns to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HURKYLS_RECALL, "Hurkyl's Recall", "{1}{U}").spell(
        vec![TargetSpec::player()],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .owned_by(ControllerFilter::TargetPlayer(0)),
        )),
    )
}
