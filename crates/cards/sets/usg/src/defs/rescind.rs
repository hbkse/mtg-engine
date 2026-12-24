use crate::ids::RESCIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rescind: Return target permanent to its owner's hand.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESCIND, "Rescind", "{1}{U}{U}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
