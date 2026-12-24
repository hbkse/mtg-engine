use crate::ids::SIGILED_CONTENDER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sigiled Contender: This creature has lifelink as long as it has a +1/+1 counter on it. (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGILED_CONTENDER,
        "Sigiled Contender",
        "{3}{W}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().with_counter(CounterKind::PlusOnePlusOne),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
}
