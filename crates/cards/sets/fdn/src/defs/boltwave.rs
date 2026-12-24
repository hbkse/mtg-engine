use crate::ids::BOLTWAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Boltwave: Boltwave deals 3 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOLTWAVE, "Boltwave", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Fixed(3),
        },
    )
}
