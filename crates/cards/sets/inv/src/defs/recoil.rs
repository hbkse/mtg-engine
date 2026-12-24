use crate::helpers::*;
use crate::ids::RECOIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Recoil: Return target permanent to its owner's hand. Then that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECOIL, "Recoil", "{1}{U}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            discard_for(1, PlayerRef::OwnerOfTarget(0)),
        ]),
    )
}
