use crate::ids::FLASH_FLOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flash Flood: Choose one —
// • Destroy target red permanent.
// • Return target Mountain to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASH_FLOOD, "Flash Flood", "{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Red),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Mountain"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
