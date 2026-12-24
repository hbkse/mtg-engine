use crate::helpers::*;
use crate::ids::GOREX_THE_TOMBSHELL;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gorex, the Tombshell: As an additional cost to cast this spell, you may exile any number of creature cards from your graveyard. This spell costs {2} less to cast for each card exiled this way.
// Deathtouch
// Whenever Gorex attacks or dies, choose a card at random exiled with Gorex and put that card into its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOREX_THE_TOMBSHELL,
        "Gorex, the Tombshell",
        "{6}{B}{B}",
        &["Zombie", "Turtle"],
        4,
        4,
    )
    .legendary()
    // Rules 601.2b / 601.2f: the cards exiled reduce the total cost, never
    // below {B}{B}.
    .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature),
        together: vec![],
    }))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        2,
    )))
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::this_dies()]),
            vec![],
            Effect::seq(vec![
                // Rule 607.2q: the cards exiled paying the spell's cost.
                Effect::ChooseAtRandom {
                    among: Objects::ExiledWithThis,
                    filter: ObjectFilter::card_in_exile(),
                    count: 1,
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever Gorex attacks or dies, choose a card at random exiled with Gorex and put that card into its owner's hand."),
    )
}
