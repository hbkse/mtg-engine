use crate::ids::WITS_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Wit's End: Target player discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WITS_END, "Wit's End", "{5}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: None,
        },
    )
}
