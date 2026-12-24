use crate::ids::DEMATERIALIZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dematerialize: Return target permanent to its owner's hand.
// Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMATERIALIZE, "Dematerialize", "{3}{U}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{5}{U}{U}"))
}
