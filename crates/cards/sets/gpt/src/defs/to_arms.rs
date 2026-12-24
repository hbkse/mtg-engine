use crate::helpers::*;
use crate::ids::TO_ARMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// To Arms!: Untap all creatures you control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TO_ARMS, "To Arms!", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(creatures_you_control())),
            Effect::draw(1),
        ]),
    )
}
