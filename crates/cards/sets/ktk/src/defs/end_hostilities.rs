use crate::ids::END_HOSTILITIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// End Hostilities: Destroy all creatures and all permanents attached to creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(END_HOSTILITIES, "End Hostilities", "{3}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().attached_to(ObjectFilter::creature()),
        ]))),
    )
}
