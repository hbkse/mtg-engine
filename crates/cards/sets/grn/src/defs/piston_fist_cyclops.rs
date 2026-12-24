use crate::helpers::*;
use crate::ids::PISTON_FIST_CYCLOPS;
use mtg_engine_core::ability::{Ability, Keyword::Defender, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Piston-Fist Cyclops: Defender
// As long as you've cast an instant or sorcery spell this turn, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PISTON_FIST_CYCLOPS,
        "Piston-Fist Cyclops",
        "{1}{U/R}{U/R}",
        &["Cyclops"],
        4,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(Ability::as_long_as(
        Condition::happened_this_turn(EventFilter::cast(Who::You, instant_or_sorcery_spell())),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
