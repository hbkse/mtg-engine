use crate::ids::DEFEND_THE_CELESTUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Defend the Celestus: Distribute three +1/+1 counters among one, two, or three target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFEND_THE_CELESTUS, "Defend the Celestus", "{2}{G}{G}").spell(
        vec![
            TargetSpec::creature()
                .you_control()
                .divided_among_at_most(3, 3),
        ],
        Effect::PutCounters {
            on: Objects::EachTarget,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Listings,
        },
    )
}
