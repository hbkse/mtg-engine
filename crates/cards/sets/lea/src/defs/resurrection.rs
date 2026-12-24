use crate::helpers::*;
use crate::ids::RESURRECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Resurrection: Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESURRECTION, "Resurrection", "{2}{W}{W}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
