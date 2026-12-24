use crate::ids::THE_TOYMAKERS_TRAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// The Toymaker's Trap: At the beginning of your upkeep, secretly choose a number between 1 and 5 that hasn't been chosen. If you do, an opponent guesses which number you chose, then you reveal the number you chose. If they guessed wrong, they lose life equal to the number they guessed and you draw a card. If they guessed right, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_TOYMAKERS_TRAP, "The Toymaker's Trap", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::guess_a_secret_number(
                (1, 5),
                PlayerRef::EachOpponent,
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::GuessedNumber,
                    },
                    Effect::draw(1),
                ]),
                Effect::sacrifice(Objects::This),
            ),
        )
        .with_text("At the beginning of your upkeep, secretly choose a number between 1 and 5 that hasn't been chosen. If you do, an opponent guesses which number you chose, then you reveal the number you chose. If they guessed wrong, they lose life equal to the number they guessed and you draw a card. If they guessed right, sacrifice this enchantment."),
    )
}
