use crate::ids::WARDSCALE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wardscale Dragon: Flying
// As long as this creature is attacking, defending player can't cast spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDSCALE_DRAGON,
        "Wardscale Dragon",
        "{4}{W}{W}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 508.5: the defending player is the attacking player's opponent
    // here (two players).
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking(),
        },
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
}
