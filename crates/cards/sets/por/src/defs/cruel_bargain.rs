use crate::ids::CRUEL_BARGAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Cruel Bargain: Draw four cards. You lose half your life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUEL_BARGAIN, "Cruel Bargain", "{B}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(4),
            // Rule 107.1a: rounded up.
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    round_up: true,
                },
            },
        ]),
    )
}
