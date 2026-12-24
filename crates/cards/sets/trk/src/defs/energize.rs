use crate::ids::ENERGIZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Energize: Return target creature an opponent controls to its owner's hand.
// Beam me up {3}{U} (You may cast this card from your graveyard for {3}{U} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENERGIZE, "Energize", "{1}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::beam_me_up("{3}{U}"))
}
