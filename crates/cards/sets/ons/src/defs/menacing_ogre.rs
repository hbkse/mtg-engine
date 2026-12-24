use crate::ids::MENACING_OGRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Menacing Ogre: Trample, haste
// When this creature enters, each player secretly chooses a number. Then those numbers are revealed. Each player with the highest number loses that much life. If you are one of those players, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MENACING_OGRE, "Menacing Ogre", "{3}{R}{R}", &["Ogre"], 3, 3)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::secretly_choose_numbers(PlayerRef::EachPlayer, 0),
                Effect::LoseLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::IfElse {
                        condition: Box::new(highest()),
                        then: Box::new(Amount::ChosenNumber),
                        otherwise: Box::new(Amount::Fixed(0)),
                    },
                },
                Effect::when(
                    Condition::ForAnyPlayer {
                        players: PlayerRef::Controller,
                        condition: Box::new(highest()),
                    },
                    Effect::plus_one_counters_on_self(2),
                ),
            ]))
            .with_text("When this creature enters, each player secretly chooses a number. Then those numbers are revealed. Each player with the highest number loses that much life. If you are one of those players, put two +1/+1 counters on this creature."),
        )
}

/// "That player" is one of the players with the highest number.
fn highest() -> Condition {
    Condition::AmountEquals {
        amount: Amount::Minus(
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(Amount::ChosenNumber),
            }),
            Box::new(Amount::ChosenNumber),
        ),
        n: 0,
    }
}
