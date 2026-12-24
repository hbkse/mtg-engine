use crate::ids::LIGHTWALKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Lightwalker: This creature has flying as long as it has a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTWALKER,
        "Lightwalker",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
