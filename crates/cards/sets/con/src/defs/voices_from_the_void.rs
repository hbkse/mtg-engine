use crate::helpers::*;
use crate::ids::VOICES_FROM_THE_VOID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Voices from the Void: Domain — Target player discards a card for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOICES_FROM_THE_VOID, "Voices from the Void", "{4}{B}").spell(
        vec![TargetSpec::player()],
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: Some(domain()),
        },
    )
}
