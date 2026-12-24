use crate::ids::TWILIGHT_PROPHET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Twilight Prophet: Flying
// Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// At the beginning of your upkeep, if you have the city's blessing, reveal the top card of your library and put it into your hand. Each opponent loses X life and you gain X life, where X is that card's mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // The card in hand is the new object it became (rule 400.7).
    let x = || Amount::Quantity {
        of: Objects::named("returned"),
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(
        TWILIGHT_PROPHET,
        "Twilight Prophet",
        "{2}{B}{B}",
        &["Vampire", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::You),
            Condition::citys_blessing(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::ReturnToHand(top()).named("returned"),
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: x(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, if you have the city's blessing, reveal the top card of your library and put it into your hand. Each opponent loses X life and you gain X life, where X is that card's mana value."),
    )
}
