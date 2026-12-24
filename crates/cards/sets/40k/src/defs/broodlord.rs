use crate::helpers::*;
use crate::ids::BROODLORD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Broodlord: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Brood Telepathy — When this creature enters, distribute X +1/+1 counters among any number of other target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROODLORD, "Broodlord", "{X}{3}{G}", &["Tyranid"], 3, 3)
        .ravenous()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    // Rules 601.2d / 603.3d: X is what was chosen for the spell (107.3m), divided as the ability is put on the stack.
                    TargetSpec::object(creatures_you_control().other()).divided_x(),
                ],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            )
            .with_text("Brood Telepathy — When this creature enters, distribute X +1/+1 counters among any number of other target creatures you control."),
        )
}
