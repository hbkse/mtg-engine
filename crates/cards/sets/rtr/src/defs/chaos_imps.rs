use crate::helpers::*;
use crate::ids::CHAOS_IMPS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Chaos Imps: Flying
// This creature has trample as long as it has a +1/+1 counter on it.
// Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAOS_IMPS, "Chaos Imps", "{4}{R}{R}", &["Imp"], 6, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Trample)),
            },
        ))
        .unleash()
}
