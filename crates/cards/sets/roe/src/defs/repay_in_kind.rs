use crate::ids::REPAY_IN_KIND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Repay in Kind: Each player's life total becomes the lowest life total among all players.
pub fn card() -> CardDefinition {
    // The lowest of every life total: yours, and the least among opponents
    // (the greatest negated life, negated).
    let lowest = Amount::Min(vec![
        Amount::LifeOf(PlayerRef::Controller),
        Amount::Scaled(
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachOpponent,
                amount: Box::new(Amount::Scaled(
                    Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                    -1,
                )),
            }),
            -1,
        ),
    ]);
    CardDefinition::sorcery(REPAY_IN_KIND, "Repay in Kind", "{5}{B}{B}").spell(
        vec![],
        Effect::SetLifeTotal {
            player: PlayerRef::EachPlayer,
            amount: lowest,
        },
    )
}
