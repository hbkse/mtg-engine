use crate::helpers::*;
use crate::ids::AETHER_HELIX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Aether Helix: Return target permanent to its owner's hand. Return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AETHER_HELIX, "Aether Helix", "{3}{G}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent()),
            TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control()),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
