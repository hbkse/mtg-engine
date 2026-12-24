use crate::ids::MYSTERIOUS_PATHLIGHTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mysterious Pathlighter: Flying
// Each creature you control that has an Adventure enters with an additional +1/+1 counter on it. (It doesn't need to have gone on the adventure first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTERIOUS_PATHLIGHTER,
        "Mysterious Pathlighter",
        "{2}{W}",
        &["Faerie"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::creature().you_control().with_adventure(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
}
