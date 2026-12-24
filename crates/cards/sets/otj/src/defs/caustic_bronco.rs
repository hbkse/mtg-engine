use crate::ids::CAUSTIC_BRONCO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Caustic Bronco: Whenever this creature attacks, reveal the top card of your library and put it into your hand. You lose life equal to that card's mana value if this creature isn't saddled. Otherwise, each opponent loses that much life.
// Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // The card in hand is the new object it became (rule 400.7).
    let value = || Amount::Quantity {
        of: Objects::named("returned"),
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(
        CAUSTIC_BRONCO,
        "Caustic Bronco",
        "{1}{B}",
        &["Snake", "Horse", "Mount"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::ReturnToHand(top()).named("returned"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().saddled(true),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: value(),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: value(),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, reveal the top card of your library and put it into your hand. You lose life equal to that card's mana value if this creature isn't saddled. Otherwise, each opponent loses that much life."),
    )
    .with_ability(Ability::saddle(3))
}
