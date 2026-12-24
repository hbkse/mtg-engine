use crate::ids::LAPSE_OF_CERTAINTY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lapse of Certainty: Counter target spell. If that spell is countered this way, put it on top of its owner's library instead of into that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAPSE_OF_CERTAINTY, "Lapse of Certainty", "{2}{W}").spell(
        vec![TargetSpec::spell()],
        Effect::CounterInstead {
            target: 0,
            spells: ObjectFilter::spell(),
            to: CounteredDestination::TopOfLibrary,
        },
    )
}
