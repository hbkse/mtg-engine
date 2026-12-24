use crate::ids::DARK_CONFIDANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Dark Confidant: At the beginning of your upkeep, reveal the top card of your library and put that card into your hand. You lose life equal to its mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(DARK_CONFIDANT, "Dark Confidant", "{1}{B}", &["Human", "Wizard"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::ReturnToHand(top()).named("returned"),
                    // The card in hand is the new object it became (rule 400.7).
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Quantity {
                            of: Objects::named("returned"),
                            what: Quantity::ManaValue,
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, reveal the top card of your library and put that card into your hand. You lose life equal to its mana value."),
        )
}
