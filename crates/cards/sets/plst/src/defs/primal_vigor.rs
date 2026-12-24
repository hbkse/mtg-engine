use crate::ids::PRIMAL_VIGOR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Primal Vigor: If one or more tokens would be created, twice that many of those tokens are created instead.
// If one or more +1/+1 counters would be put on a creature, twice that many +1/+1 counters are put on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMAL_VIGOR, "Primal Vigor", "{4}{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: None,
            },
            instead: Instead::Double,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::creature(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::Double,
        }))
}
