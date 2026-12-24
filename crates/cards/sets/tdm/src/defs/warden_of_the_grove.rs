use crate::helpers::*;
use crate::ids::WARDEN_OF_THE_GROVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Warden of the Grove: At the beginning of your end step, put a +1/+1 counter on this creature.
// Whenever another nontoken creature you control enters, it endures X, where X is the number of counters on this creature. (Put X +1/+1 counters on the creature that entered or create an X/X white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARDEN_OF_THE_GROVE, "Warden of the Grove", "{2}{G}", &["Hydra"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("At the beginning of your end step, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().you_control().other().token(false)),
                vec![],
                Effect::endure(
                    Objects::Triggering,
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TotalCounters,
                    },
                ),
            )
            .with_text("Whenever another nontoken creature you control enters, it endures X, where X is the number of counters on this creature."),
        )
}
