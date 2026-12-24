use crate::ids::UNEXPLAINED_DISAPPEARANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unexplained Disappearance: Return target creature to its owner's hand.
// Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        UNEXPLAINED_DISAPPEARANCE,
        "Unexplained Disappearance",
        "{1}{U}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::surveil(1),
        ]),
    )
}
