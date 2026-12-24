use crate::ids::REVIVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Revive: Return target green card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVIVE, "Revive", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .color(Color::Green),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
