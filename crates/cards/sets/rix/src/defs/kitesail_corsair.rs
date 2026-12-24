use crate::ids::KITESAIL_CORSAIR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kitesail Corsair: This creature has flying as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITESAIL_CORSAIR,
        "Kitesail Corsair",
        "{1}{U}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
