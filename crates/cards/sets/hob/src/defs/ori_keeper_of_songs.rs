use crate::ids::ORI_KEEPER_OF_SONGS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Ori, Keeper of Songs: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// As long as you have an enduring story, Ori gets +1/+0 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORI_KEEPER_OF_SONGS,
        "Ori, Keeper of Songs",
        "{2}{W}",
        &["Dwarf", "Bard"],
        3,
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
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}
