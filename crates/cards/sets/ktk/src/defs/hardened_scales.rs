use crate::helpers::*;
use crate::ids::HARDENED_SCALES;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::object::CounterKind;

// Hardened Scales: If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HARDENED_SCALES, "Hardened Scales", "{G}").with_ability(
        Ability::Static(StaticAbility::Replace {
            // Rule 614.1a: one more (122.6).
            event: ProposedEvent::counters_put(
                creatures_you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::any(),
            ),
            instead: Instead::plus(1),
        }),
    )
}
