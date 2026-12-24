use crate::helpers::*;
use crate::ids::ULNA_ALLEY_SHOPKEEP;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Ulna Alley Shopkeep: Menace (This creature can't be blocked except by two or more creatures.)
// Infusion — This creature gets +2/+0 as long as you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULNA_ALLEY_SHOPKEEP,
        "Ulna Alley Shopkeep",
        "{2}{B}",
        &["Goblin", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::as_long_as(
        gained_life_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
