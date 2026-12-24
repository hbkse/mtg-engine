use crate::ids::SORCEROUS_SIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Sorcerous Sight: Look at target opponent's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SORCEROUS_SIGHT, "Sorcerous Sight", "{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
            Effect::draw(1),
        ]),
    )
}
