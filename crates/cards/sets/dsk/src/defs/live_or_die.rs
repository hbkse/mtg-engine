use crate::helpers::*;
use crate::ids::LIVE_OR_DIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Live or Die: Choose one —
// • Return target creature card from your graveyard to the battlefield.
// • Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIVE_OR_DIE, "Live or Die", "{3}{B}{B}").modal(vec![
        (
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ),
        (
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
