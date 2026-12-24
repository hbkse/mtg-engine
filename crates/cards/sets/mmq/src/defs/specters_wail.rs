use crate::ids::SPECTERS_WAIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Specter's Wail: Target player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPECTERS_WAIL, "Specter's Wail", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::DiscardAtRandom {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(1),
        },
    )
}
