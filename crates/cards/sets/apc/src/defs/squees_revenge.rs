use crate::ids::SQUEES_REVENGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Squee's Revenge: Choose a number. Flip a coin that many times or until you lose a flip, whichever comes first. If you win all the flips, draw two cards for each flip.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SQUEES_REVENGE, "Squee's Revenge", "{1}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 107.1: any number, 0 included.
            Effect::ChooseNumber { min: 0, max: None },
            Effect::FlipCoinsUntilLost {
                player: PlayerRef::Controller,
                at_most: Some(Amount::ChosenNumber),
            }
            .named("wins"),
            // Rule 705.2: "wins" is the flips won.
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::Minus(
                        Box::new(Amount::ChosenNumber),
                        Box::new(Amount::named("wins")),
                    ),
                    n: 0,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Scaled(Box::new(Amount::ChosenNumber), 2),
                },
            ),
        ]),
    )
}
