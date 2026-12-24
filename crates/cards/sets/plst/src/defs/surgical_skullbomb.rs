use crate::helpers::*;
use crate::ids::SURGICAL_SKULLBOMB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Surgical Skullbomb: {1}, Sacrifice this artifact: Draw a card.
// {2}{U}, Sacrifice this artifact: Return target creature to its owner's hand. Draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    skullbomb(
        SURGICAL_SKULLBOMB,
        "Surgical Skullbomb",
        "{2}{U}",
        "Return target creature to its owner's hand.",
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
