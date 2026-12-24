use crate::ids::CREW_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crew Captain: Haste
// This creature has indestructible as long as it entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CREW_CAPTAIN,
        "Crew Captain",
        "{B}{R}{G}",
        &["Human", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().entered_zone_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
}
