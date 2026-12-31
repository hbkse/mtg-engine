use crate::ids::DOUBLING_SEASON;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Doubling Season: If an effect would create one or more tokens under your control, it creates twice that many of those tokens instead. If an effect would put one or more counters on a permanent you control, it puts twice that many of those counters on that permanent instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOUBLING_SEASON, "Doubling Season", "{4}{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: None,
            },
            instead: Instead::Double,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::permanent().you_control(),
                None,
                Who::Any,
            )
            .by_an_effect(),
            instead: Instead::Double,
        }))
}
