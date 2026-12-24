use crate::ids::AVEN_HEARTSTABBER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aven Heartstabber: Flying
// As long as there are five or more mana values among cards in your graveyard, this creature gets +2/+2 and has deathtouch.
// When this creature dies, mill two cards, then draw a card.
pub fn card() -> CardDefinition {
    let five_mana_values = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            what: Aggregate::DistinctManaValues,
        },
        n: 5,
    };
    CardDefinition::creature(
        AVEN_HEARTSTABBER,
        "Aven Heartstabber",
        "{U}{B}",
        &["Bird", "Assassin"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        five_mana_values(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::as_long_as(
        five_mana_values(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::draw(1),
        ]))
        .with_text("When this creature dies, mill two cards, then draw a card."),
    )
}
