use crate::helpers::*;
use crate::ids::FANGS_OF_KALONIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fangs of Kalonia: Put a +1/+1 counter on target creature you control, then double the number of +1/+1 counters on each creature that had a +1/+1 counter put on it this way.
// Overload {4}{G}{G} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    // "Each creature that had a +1/+1 counter put on it this way": those the
    // counter was actually put on (rule 608.2c).
    let fangs = |on: Objects| {
        Effect::seq(vec![
            plus_one_counter_on(on).named("bitten"),
            Effect::DoubleCounters {
                on: Objects::named("bitten"),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        ])
    };
    CardDefinition::sorcery(FANGS_OF_KALONIA, "Fangs of Kalonia", "{1}{G}")
        .spell(
            vec![TargetSpec::creature().you_control()],
            fangs(Objects::Target(0)),
        )
        .with_overload(
            "{4}{G}{G}",
            fangs(Objects::Matching(creatures_you_control())),
        )
}
