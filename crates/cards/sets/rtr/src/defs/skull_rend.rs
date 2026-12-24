use crate::helpers::*;
use crate::ids::SKULL_REND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Skull Rend: Skull Rend deals 2 damage to each opponent. Those players each discard two cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKULL_REND, "Skull Rend", "{3}{B}{R}").spell(
        vec![],
        Effect::seq(vec![
            damage_each_opponent(2),
            Effect::DiscardAtRandom {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
