use crate::ids::THE_KENRITHS_ROYAL_FUNERAL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Kenriths' Royal Funeral: When The Kenriths' Royal Funeral enters, exile up to two target legendary creature cards from your graveyard. You draw X cards and you lose X life, where X is the greatest mana value among cards exiled this way.
// Legendary spells you cast cost {1} less to cast for each card exiled with The Kenriths' Royal Funeral.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        THE_KENRITHS_ROYAL_FUNERAL,
        "The Kenriths' Royal Funeral",
        "{2}{W}{B}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .supertype(Supertype::Legendary),
            )
            .up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                // Rule 607.2a: exiled "with" it, for the cost reduction.
                Effect::ExileWithSource(Objects::EachTarget).named("exiled"),
                Effect::SetX(Amount::Aggregate {
                    over: Objects::named("exiled"),
                    what: Aggregate::GreatestManaValue,
                }),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
        .with_text("When The Kenriths' Royal Funeral enters, exile up to two target legendary creature cards from your graveyard. You draw X cards and you lose X life, where X is the greatest mana value among cards exiled this way."),
    )
    // Rule 118.7a: {1} less for each card exiled with it (counted for this
    // permanent, rule 601.2f).
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().supertype(Supertype::Legendary),
        amount: 1,
        per: Some(ObjectFilter::card_in_exile().exiled_with_source()),
    }))
}
