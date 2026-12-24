use crate::helpers::*;
use crate::ids::CRYOGENIC_STASIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cryogenic Stasis: Tap target creature and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRYOGENIC_STASIS, "Cryogenic Stasis", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![tap_and_stun(Objects::Target(0)), Effect::draw(1)]),
    )
}
