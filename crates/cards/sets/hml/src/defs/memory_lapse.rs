use crate::ids::MEMORY_LAPSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CounteredDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Memory Lapse: Counter target spell. If that spell is countered this way, put it on top of its owner's library instead of into that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEMORY_LAPSE, "Memory Lapse", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::CounterInstead {
            target: 0,
            spells: ObjectFilter::spell(),
            to: CounteredDestination::TopOfLibrary,
        },
    )
}
