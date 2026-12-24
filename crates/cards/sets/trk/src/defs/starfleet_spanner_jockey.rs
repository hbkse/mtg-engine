use crate::helpers::*;
use crate::ids::STARFLEET_SPANNER_JOCKEY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Starfleet Spanner Jockey: Defender
// As long as you've cast a noncreature spell this turn, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFLEET_SPANNER_JOCKEY,
        "Starfleet Spanner Jockey",
        "{1}{U}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::as_long_as(
        Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
