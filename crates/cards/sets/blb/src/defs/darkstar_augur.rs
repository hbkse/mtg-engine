use crate::ids::DARKSTAR_AUGUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Darkstar Augur: Offspring {B} (You may pay an additional {B} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Flying
// At the beginning of your upkeep, reveal the top card of your library and put that card into your hand. You lose life equal to its mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        DARKSTAR_AUGUR,
        "Darkstar Augur",
        "{2}{B}",
        &["Bat", "Warlock"],
        2,
        3,
    )
    .offspring("{B}")
    .with_keywords(&[Keyword::Flying])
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
