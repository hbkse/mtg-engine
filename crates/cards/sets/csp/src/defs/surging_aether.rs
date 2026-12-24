use crate::ids::SURGING_AETHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surging Aether: Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may cast spells with the same name as this spell from among those cards without paying their mana costs. Put the rest on the bottom of your library.)
// Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGING_AETHER, "Surging Aether", "{3}{U}")
        .with_ability(Ability::ripple(4))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
