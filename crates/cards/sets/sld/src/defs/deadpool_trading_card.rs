use crate::helpers::*;
use crate::ids::DEADPOOL_TRADING_CARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Deadpool, Trading Card: As Deadpool enters, you may exchange his text box and another creature's.
// At the beginning of your upkeep, you lose 3 life.
// {3}, Sacrifice this creature: Each other player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADPOOL_TRADING_CARD,
        "Deadpool, Trading Card",
        "{2}{B}{R}",
        &["Mutant", "Mercenary", "Hero"],
        5,
        3,
    )
    .legendary()
    // Rules 612.5 / 614.1c: exchanged before he's on the battlefield, so
    // the abilities he enters with are the other creature's.
    .with_ability(Ability::as_enters_may_choose_object(
        ObjectFilter::creature().other(),
        Effect::ExchangeTextBoxes {
            a: Objects::This,
            b: Objects::named("chosen"),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("At the beginning of your upkeep, you lose 3 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::SacrificeThis],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{3}, Sacrifice this creature: Each other player draws a card."),
    )
}
