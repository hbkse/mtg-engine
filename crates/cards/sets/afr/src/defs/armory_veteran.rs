use crate::helpers::self_static;
use crate::ids::ARMORY_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Armory Veteran: As long as this creature is equipped, it has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORY_VETERAN,
        "Armory Veteran",
        "{1}{R}",
        &["Orc", "Warrior"],
        2,
        2,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().equipped(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
