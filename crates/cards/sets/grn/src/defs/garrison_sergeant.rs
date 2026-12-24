use crate::helpers::*;
use crate::ids::GARRISON_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Garrison Sergeant: This creature has double strike as long as you control a Gate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARRISON_SERGEANT,
        "Garrison Sergeant",
        "{3}{R}{W}",
        &["Lizard", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().you_control().subtype("Gate"), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(DoubleStrike)),
        },
    ))
}
