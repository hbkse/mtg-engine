use crate::helpers::*;
use crate::ids::BALOTH_PUP;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Baloth Pup: This creature has trample as long as it has a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALOTH_PUP, "Baloth Pup", "{1}{G}", &["Beast"], 3, 1).with_ability(
        self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Trample)),
            },
        ),
    )
}
