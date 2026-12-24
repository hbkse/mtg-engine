use crate::ids::GHAZBAN_OGRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Ghazbán Ogre: At the beginning of your upkeep, if a player has more life than each other player, the player with the most life gains control of this creature.
pub fn card() -> CardDefinition {
    // Two players: "a player has more life than each other player" is the
    // two life totals differing.
    let difference = |of: PlayerRef, other: PlayerRef| {
        Amount::Minus(
            Box::new(Amount::LifeOf(of)),
            Box::new(Amount::LifeOf(other)),
        )
    };
    CardDefinition::creature(GHAZBAN_OGRE, "Ghazbán Ogre", "{G}", &["Ogre"], 2, 2).with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::AmountEquals {
                amount: difference(PlayerRef::Controller, PlayerRef::EachOpponent),
                n: 0,
            })),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: difference(
                            PlayerRef::ThatPlayer,
                            PlayerRef::EachOtherThanThatPlayer,
                        ),
                        n: 1,
                    },
                    // Rule 108.4: control changes indefinitely.
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::ThatPlayer,
                        until_end_of_turn: false,
                    },
                )),
            },
        )
        .with_text("At the beginning of your upkeep, if a player has more life than each other player, the player with the most life gains control of this creature."),
    )
}
