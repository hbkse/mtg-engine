use crate::helpers::*;
use crate::ids::THORIN_OAKENSHIELD;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Thorin Oakenshield: Trample
// Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// As long as you have an enduring story, artifacts and creatures you control have ward {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORIN_OAKENSHIELD,
        "Thorin Oakenshield",
        "{R}{W}",
        &["Dwarf", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::storied())
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::GrantAbility {
            filter: artifact_or_creature().you_control(),
            ability: Box::new(Ability::ward("{1}", 0)),
        },
    ))
}
