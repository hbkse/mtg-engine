use crate::ids::GAME_OVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Game Over: This spell costs {2} less to cast if a player's life total is less than or equal to half their starting life total.
// Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAME_OVER, "Game Over", "{3}{B}{B}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            // Twice the life, compared exactly: nothing here is rounded
            // (rule 107.1a).
            condition: Some(Condition::ForAnyPlayer {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::StartingLife),
                        Box::new(Amount::Scaled(
                            Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                            2,
                        )),
                    ),
                    n: 0,
                }),
            }),
        })
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
}
