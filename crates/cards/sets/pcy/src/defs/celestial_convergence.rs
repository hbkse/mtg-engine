use crate::helpers::*;
use crate::ids::CELESTIAL_CONVERGENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Celestial Convergence: This enchantment enters with seven omen counters on it.
// At the beginning of your upkeep, remove an omen counter from this enchantment. If there are no omen counters on this enchantment, the player with the highest life total wins the game. If two or more players are tied for highest life total, the game is a draw.
pub fn card() -> CardDefinition {
    let omen = || CounterKind::Named("omen".into());
    // "Has the highest life total, or is tied for it."
    let highest = || Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            }),
        ),
        n: 0,
    };
    CardDefinition::enchantment(CELESTIAL_CONVERGENCE, "Celestial Convergence", "{2}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: omen(),
            count: Amount::Fixed(7),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: omen(),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(omen()),
                            },
                            n: 0,
                        },
                        Effect::if_else(
                            Condition::AmountAtLeast {
                                amount: Amount::CountPlayers {
                                    players: PlayerRef::EachPlayer,
                                    condition: Box::new(highest()),
                                },
                                n: 2,
                            },
                            Effect::DrawGame,
                            Effect::ForEachPlayer {
                                players: PlayerRef::EachPlayer,
                                effect: Box::new(Effect::when(
                                    highest(),
                                    Effect::WinGame {
                                        player: PlayerRef::ThatPlayer,
                                    },
                                )),
                            },
                        ),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, remove an omen counter from this enchantment. If there are no omen counters on this enchantment, the player with the highest life total wins the game. If two or more players are tied for highest life total, the game is a draw."),
        )
}
