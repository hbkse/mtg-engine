use crate::helpers::*;
use crate::ids::STITCH_TOGETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stitch Together: Return target creature card from your graveyard to your hand.
// Threshold — Return that card from your graveyard to the battlefield instead if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STITCH_TOGETHER, "Stitch Together", "{B}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::if_else(
            threshold(),
            Effect::put_onto_battlefield(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
