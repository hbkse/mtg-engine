use crate::ids::STORM_FLEET_SWASHBUCKLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Storm Fleet Swashbuckler: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// This creature has double strike as long as you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_SWASHBUCKLER,
        "Storm Fleet Swashbuckler",
        "{1}{R}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
