use crate::helpers::*;
use crate::ids::FREYALISES_WINDS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Freyalise's Winds: Whenever a permanent becomes tapped, put a wind counter on it.
// If a permanent with a wind counter on it would untap during its controller's untap step, remove all wind counters from it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FREYALISES_WINDS, "Freyalise's Winds", "{2}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::permanent()),
                vec![],
                put_counters(Objects::Triggering, named("wind"), 1),
            )
            .with_text("Whenever a permanent becomes tapped, put a wind counter on it."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::UntapsInUntapStep {
                what: ObjectFilter::permanent().with_counter(named("wind")),
            },
            instead: Instead::Effect(Box::new(Effect::RemoveCounters {
                from: Objects::Triggering,
                counter: named("wind"),
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Counters(named("wind")),
                },
            })),
        }))
}
