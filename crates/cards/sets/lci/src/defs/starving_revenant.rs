use crate::helpers::*;
use crate::ids::STARVING_REVENANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Starving Revenant: When this creature enters, surveil 2. Then for each card you put on top of your library, you draw a card and you lose 3 life.
// Descend 8 — Whenever you draw a card, if there are eight or more permanent cards in your graveyard, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARVING_REVENANT,
        "Starving Revenant",
        "{2}{B}{B}",
        &["Spirit", "Horror"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::surveil(2).named("surveiled"),
            // Rule 701.25a: the cards looked at that stayed on top are the
            // two (or fewer, if the library was short) minus the ones put
            // into the graveyard, and at most what is left.
            Effect::Repeat {
                times: Amount::Min(vec![
                    Amount::Minus(Box::new(Amount::Fixed(2)), Box::new(Amount::named("surveiled"))),
                    count(ObjectFilter::card_in_library().you_own()),
                ]),
                effect: Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    lose(3, PlayerRef::Controller),
                ])),
            },
        ]))
        .with_text("When this creature enters, surveil 2. Then for each card you put on top of your library, you draw a card and you lose 3 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::draws(Who::You, None),
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 8,
            },
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Descend 8 — Whenever you draw a card, if there are eight or more permanent cards in your graveyard, target opponent loses 1 life and you gain 1 life."),
    )
}
