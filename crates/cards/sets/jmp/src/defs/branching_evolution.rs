use crate::helpers::*;
use crate::ids::BRANCHING_EVOLUTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Branching Evolution: If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1 counters are put on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRANCHING_EVOLUTION, "Branching Evolution", "{2}{G}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                creatures_you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::Double,
        }),
    )
}
