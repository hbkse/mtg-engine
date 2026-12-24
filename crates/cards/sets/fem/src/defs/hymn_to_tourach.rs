use crate::ids::HYMN_TO_TOURACH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hymn to Tourach: Target player discards two cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HYMN_TO_TOURACH, "Hymn to Tourach", "{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::DiscardAtRandom {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(2),
        },
    )
}
