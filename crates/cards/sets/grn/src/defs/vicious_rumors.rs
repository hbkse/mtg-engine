use crate::ids::VICIOUS_RUMORS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Vicious Rumors: Vicious Rumors deals 1 damage to each opponent. Each opponent discards a card, then mills a card. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VICIOUS_RUMORS, "Vicious Rumors", "{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(1),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    },
                    Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    },
                ])),
            },
            Effect::gain_life(1),
        ]),
    )
}
