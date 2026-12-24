use crate::helpers::*;
use crate::ids::HOWLPACK_WOLF;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Howlpack Wolf: This creature can't block unless you control another Wolf or Werewolf.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOWLPACK_WOLF, "Howlpack Wolf", "{2}{R}", &["Wolf"], 3, 3)
        // Rule 509.1b.
        .with_ability(self_static(
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent()
                    .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()]))
                    .other(),
            ))),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBlock,
            },
        ))
}
