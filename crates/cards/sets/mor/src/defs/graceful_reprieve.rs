use crate::ids::GRACEFUL_REPRIEVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Graceful Reprieve: When target creature dies this turn, return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRACEFUL_REPRIEVE, "Graceful Reprieve", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        // Rule 603.7b: a delayed trigger that lasts this turn; its target 0
        // is the card the creature became (603.6c).
        Effect::delayed(
            DelayedAt::LeavesBattlefield {
                target: Objects::Target(0),
                to_graveyard: true,
                to_exile: false,
                elsewhere: false,
            },
            Effect::PutOntoBattlefield {
                what: mtg_engine_core::effect::Objects::Target(0),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .this_turn(),
    )
}
