use crate::ids::TOME_SCOUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tome Scour: Target player mills five cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOME_SCOUR, "Tome Scour", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(5),
        },
    )
}
