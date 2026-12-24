use crate::helpers::*;
use crate::ids::UNNATURAL_RESTORATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Unnatural Restoration: Return target permanent card from your graveyard to your hand. Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNNATURAL_RESTORATION, "Unnatural Restoration", "{1}{G}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_control(),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::Proliferate,
        ]),
    )
}
