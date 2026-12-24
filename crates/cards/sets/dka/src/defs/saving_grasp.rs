use crate::ids::SAVING_GRASP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saving Grasp: Return target creature you own to your hand.
// Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAVING_GRASP, "Saving Grasp", "{U}")
        .with_ability(Ability::flashback("{W}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_own())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
