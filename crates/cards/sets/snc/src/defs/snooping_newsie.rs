use crate::ids::SNOOPING_NEWSIE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Snooping Newsie: When this creature enters, mill two cards. (Put the top two cards of your library into your graveyard.)
// As long as there are five or more mana values among cards in your graveyard, this creature gets +1/+1 and has lifelink.
pub fn card() -> CardDefinition {
    let five_mana_values = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            what: Aggregate::DistinctManaValues,
        },
        n: 5,
    };
    CardDefinition::creature(
        SNOOPING_NEWSIE,
        "Snooping Newsie",
        "{U}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: mtg_engine_core::effect::PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this creature enters, mill two cards."),
    )
    .with_ability(Ability::as_long_as(
        five_mana_values(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        five_mana_values(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
