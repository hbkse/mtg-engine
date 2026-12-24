use crate::ids::FLAME_RIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Flame Rift deals 4 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_RIFT, "Flame Rift", "{1}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachPlayer),
            amount: Amount::Fixed(4),
        },
    )
}
