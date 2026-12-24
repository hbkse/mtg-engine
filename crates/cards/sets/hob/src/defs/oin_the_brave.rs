use crate::helpers::*;
use crate::ids::OIN_THE_BRAVE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Óin the Brave: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// As long as you have an enduring story, Óin gets +1/+0 and has haste.
// {1}, {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OIN_THE_BRAVE,
        "Óin the Brave",
        "{1}{R}",
        &["Dwarf", "Warrior"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, {T}, Discard a card: Draw a card."),
    )
}
