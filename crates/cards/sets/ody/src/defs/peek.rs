use crate::ids::PEEK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Peek: Look at target player's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PEEK, "Peek", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
            Effect::draw(1),
        ]),
    )
}
