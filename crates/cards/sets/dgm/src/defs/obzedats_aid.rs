use crate::helpers::*;
use crate::ids::OBZEDATS_AID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Obzedat's Aid: Return target permanent card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OBZEDATS_AID, "Obzedat's Aid", "{3}{W}{B}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_own(),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    )
}
