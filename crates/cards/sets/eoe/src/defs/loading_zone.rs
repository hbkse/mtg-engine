use crate::ids::LOADING_ZONE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Loading Zone: If one or more counters would be put on a creature, Spacecraft, or Planet you control, twice that many of each of those kinds of counters are put on it instead.
// Warp {G} (You may cast this card from your hand for its warp cost. Exile this enchantment at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LOADING_ZONE, "Loading Zone", "{3}{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature(),
                    ObjectFilter::permanent().subtype("Spacecraft"),
                    ObjectFilter::permanent().subtype("Planet"),
                ]),
                None,
                Who::Any,
            ),
            instead: Instead::Double,
        }))
        .with_ability(Ability::warp("{G}"))
}
