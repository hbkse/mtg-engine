use crate::helpers::*;
use crate::ids::NATURES_SPIRAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Nature's Spiral: Return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_SPIRAL, "Nature's Spiral", "{1}{G}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
