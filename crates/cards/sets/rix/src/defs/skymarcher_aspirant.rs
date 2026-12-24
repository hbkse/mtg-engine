use crate::ids::SKYMARCHER_ASPIRANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Skymarcher Aspirant: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// This creature has flying as long as you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYMARCHER_ASPIRANT,
        "Skymarcher Aspirant",
        "{W}",
        &["Vampire", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
