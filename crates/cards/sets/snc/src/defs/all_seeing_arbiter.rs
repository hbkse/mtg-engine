use crate::helpers::*;
use crate::ids::ALL_SEEING_ARBITER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// All-Seeing Arbiter: Flying
// Whenever this creature enters or attacks, draw two cards, then discard a card.
// Whenever you discard a card, target creature an opponent controls gets -X/-0 until your next turn, where X is the number of different mana values among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALL_SEEING_ARBITER,
        "All-Seeing Arbiter",
        "{4}{U}{U}",
        &["Avatar"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        )
        .with_text("Whenever this creature enters or attacks, draw two cards, then discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![TargetSpec::object(opponents_creature())],
            // X is computed once as this resolves (608.2h).
            Effect::UntilYourNextTurn(Box::new(Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                        what: Aggregate::DistinctManaValues,
                    }),
                    -1,
                ),
                toughness: Amount::Fixed(0),
            })),
        )
        .with_text("Whenever you discard a card, target creature an opponent controls gets -X/-0 until your next turn, where X is the number of different mana values among cards in your graveyard."),
    )
}
