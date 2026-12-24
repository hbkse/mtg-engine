use crate::helpers::*;
use crate::ids::THORNFIST_STRIKER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Thornfist Striker: Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// Infusion — Creatures you control get +1/+0 and have trample as long as you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNFIST_STRIKER,
        "Thornfist Striker",
        "{2}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(Ability::as_long_as(
        gained_life_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        gained_life_this_turn(),
        StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::Keyword(Trample)),
        },
    ))
}
