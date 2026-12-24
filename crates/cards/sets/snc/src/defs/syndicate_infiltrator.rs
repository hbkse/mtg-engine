use crate::ids::SYNDICATE_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Syndicate Infiltrator: Flying
// As long as there are five or more mana values among cards in your graveyard, this creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDICATE_INFILTRATOR,
        "Syndicate Infiltrator",
        "{2}{U}{B}",
        &["Vampire", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                what: Aggregate::DistinctManaValues,
            },
            n: 5,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
