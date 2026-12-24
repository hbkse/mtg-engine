use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::CLAIRVOYANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Clairvoyance: Look at target player's hand.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLAIRVOYANCE, "Clairvoyance", "{U}").spell(
        vec![TargetSpec::player()],
        then_draw_next_upkeep(Effect::look_at_hand(ControllerFilter::TargetPlayer(0))),
    )
}
