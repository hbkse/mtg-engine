use crate::helpers::*;
use crate::ids::SUN_QUAN_LORD_OF_WU;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sun Quan, Lord of Wu: Creatures you control have horsemanship. (They can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_QUAN_LORD_OF_WU,
        "Sun Quan, Lord of Wu",
        "{4}{U}{U}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(have(
        creatures_you_control(),
        Ability::Keyword(Keyword::Horsemanship),
    ))
}
