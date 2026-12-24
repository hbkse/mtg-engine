use crate::ids::BLESSED_WIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Blessed Wind: Target player's life total becomes 20.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLESSED_WIND, "Blessed Wind", "{7}{W}{W}").spell(
        vec![TargetSpec::player()],
        Effect::SetLifeTotal {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(20),
        },
    )
}
