use crate::ids::REPULSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Repulse: Return target creature to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPULSE, "Repulse", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
