use crate::ids::MANA_CLASH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mana Clash: You and target opponent each flip a coin. Mana Clash deals 1 damage to each player whose coin comes up tails. Repeat this process until both players' coins come up heads on the same flip.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANA_CLASH, "Mana Clash", "{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::RepeatWhile {
            effect: Box::new(Effect::seq(vec![
                Effect::EachFlipsCoin {
                    players: vec![PlayerRef::Controller, PlayerRef::Target(0)],
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::CoinCameUpTails),
                    amount: Amount::Fixed(1),
                },
            ])),
            // Until both come up heads on the same flip.
            condition: Condition::ForAnyPlayer {
                players: PlayerRef::CoinCameUpTails,
                condition: Box::new(Condition::All(vec![])),
            },
        },
    )
}
