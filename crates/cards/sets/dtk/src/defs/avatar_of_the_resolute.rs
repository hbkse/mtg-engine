use crate::helpers::*;
use crate::ids::AVATAR_OF_THE_RESOLUTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Avatar of the Resolute: Reach, trample
// This creature enters with a +1/+1 counter on it for each other creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_THE_RESOLUTE,
        "Avatar of the Resolute",
        "{G}{G}",
        &["Avatar"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(
            creatures_you_control()
                .other()
                .with_counter(CounterKind::PlusOnePlusOne),
        ),
        condition: None,
    }))
}
