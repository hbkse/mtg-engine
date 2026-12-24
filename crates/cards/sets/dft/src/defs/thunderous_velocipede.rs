use crate::helpers::*;
use crate::ids::THUNDEROUS_VELOCIPEDE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;

// Thunderous Velocipede: Trample
// Each other Vehicle and creature you control enters with an additional +1/+1 counter on it if its mana value is 4 or less. Otherwise, it enters with three additional +1/+1 counters on it.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDEROUS_VELOCIPEDE, "Thunderous Velocipede", "{1}{G}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: creature_or_vehicle()
                .you_control()
                .other()
                .max_mana_value(4),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: creature_or_vehicle()
                .you_control()
                .other()
                .min_mana_value(5),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(Ability::crew(3))
}
