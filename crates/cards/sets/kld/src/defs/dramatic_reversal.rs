use crate::helpers::*;
use crate::ids::DRAMATIC_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dramatic Reversal: Untap all nonland permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAMATIC_REVERSAL, "Dramatic Reversal", "{1}{U}").spell(
        vec![],
        Effect::Untap(Objects::Matching(nonland_permanent().you_control())),
    )
}
