use crate::helpers::*;
use crate::ids::HAMLET_VANGUARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hamlet Vanguard: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// This creature enters with two +1/+1 counters on it for each other nontoken Human you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMLET_VANGUARD,
        "Hamlet Vanguard",
        "{2}{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Human")
                    .token(false)
                    .other(),
            )),
            2,
        ),
        condition: None,
    }))
}
