use crate::helpers::*;
use crate::ids::ROGUES_GALLERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Rogues' Gallery: For each color, return up to one target creature card of that color from your graveyard to your hand.
pub fn card() -> CardDefinition {
    // One "target" word for all five: the same card can't be chosen twice.
    let of = |color: Color| {
        TargetSpec::object(creature_card_in_your_graveyard().color(color)).optional()
    };
    CardDefinition::sorcery(ROGUES_GALLERY, "Rogues' Gallery", "{2}{B}").spell(
        vec![
            of(Color::White),
            of(Color::Blue),
            of(Color::Black),
            of(Color::Red),
            of(Color::Green),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
