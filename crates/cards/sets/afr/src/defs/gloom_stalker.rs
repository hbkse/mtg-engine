use crate::ids::GLOOM_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Gloom Stalker: As long as you've completed a dungeon, this creature has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOOM_STALKER,
        "Gloom Stalker",
        "{2}{W}",
        &["Dwarf", "Ranger"],
        2,
        3,
    )
    // Rule 309.7.
    .with_ability(Ability::as_long_as(
        Condition::completed_dungeon(None),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
