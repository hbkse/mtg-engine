use crate::helpers::*;
use crate::ids::WILD_MAMMOTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wild Mammoth: At the beginning of your upkeep, if a player controls more creatures than each other player, the player who controls the most creatures gains control of this creature.
pub fn card() -> CardDefinition {
    // Two players: someone controls more creatures than each other player
    // exactly when the two counts differ.
    let theirs_minus_yours = || {
        Amount::Minus(
            Box::new(count(ObjectFilter::creature().opponent_controls())),
            Box::new(count(ObjectFilter::creature().you_control())),
        )
    };
    let yours_minus_theirs = || {
        Amount::Minus(
            Box::new(count(ObjectFilter::creature().you_control())),
            Box::new(count(ObjectFilter::creature().opponent_controls())),
        )
    };
    // Rule 108.4: control changes indefinitely.
    let gain_control = |player: PlayerRef| Effect::GainControl {
        what: Objects::This,
        player,
        until_end_of_turn: false,
    };
    CardDefinition::creature(WILD_MAMMOTH, "Wild Mammoth", "{2}{G}", &["Elephant"], 3, 4)
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(Condition::AmountEquals {
                    amount: theirs_minus_yours(),
                    n: 0,
                })),
                vec![],
                // As it resolves: either player may have come to control it,
                // or the most creatures, since it triggered (608.2h).
                Effect::seq(vec![
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: theirs_minus_yours(),
                            n: 1,
                        },
                        gain_control(PlayerRef::EachOpponent),
                    ),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: yours_minus_theirs(),
                            n: 1,
                        },
                        gain_control(PlayerRef::Controller),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, if a player controls more creatures than each other player, the player who controls the most creatures gains control of this creature."),
        )
}
