use crate::ids::TRISKAIDEKAPHOBIA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Triskaidekaphobia: At the beginning of your upkeep, choose one —
// • Each player with exactly 13 life loses the game, then each player gains 1 life.
// • Each player with exactly 13 life loses the game, then each player loses 1 life.
pub fn card() -> CardDefinition {
    // Rule 104.3: each player at exactly 13 life loses.
    let thirteen_loses = || Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::when(
            Condition::AmountEquals {
                amount: Amount::LifeOf(PlayerRef::ThatPlayer),
                n: 13,
            },
            Effect::LoseGame {
                player: PlayerRef::ThatPlayer,
            },
        )),
    };
    CardDefinition::enchantment(TRISKAIDEKAPHOBIA, "Triskaidekaphobia", "{3}{B}").with_ability(
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        thirteen_loses(),
                        Effect::GainLife {
                            player: PlayerRef::EachPlayer,
                            amount: Amount::Fixed(1),
                        },
                    ]),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        thirteen_loses(),
                        Effect::LoseLife {
                            player: PlayerRef::EachPlayer,
                            amount: Amount::Fixed(1),
                        },
                    ]),
                ),
            ],
            false,
        )
        .with_text("At the beginning of your upkeep, choose one —\n• Each player with exactly 13 life loses the game, then each player gains 1 life.\n• Each player with exactly 13 life loses the game, then each player loses 1 life."),
    )
}
