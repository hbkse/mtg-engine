use crate::helpers::*;
use crate::ids::SKYRIDER_TRAINEE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skyrider Trainee: This creature has flying as long as it's enchanted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYRIDER_TRAINEE,
        "Skyrider Trainee",
        "{4}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().enchanted(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
