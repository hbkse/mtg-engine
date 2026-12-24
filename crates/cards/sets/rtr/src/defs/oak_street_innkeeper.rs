use crate::helpers::*;
use crate::ids::OAK_STREET_INNKEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oak Street Innkeeper: During turns other than yours, tapped creatures you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAK_STREET_INNKEEPER,
        "Oak Street Innkeeper",
        "{2}{G}",
        &["Elf"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::YourTurn)),
        StaticAbility::GrantAbility {
            filter: creatures_you_control().tapped(true),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
