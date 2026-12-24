use crate::ids::TIME_AND_TIDE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Time and Tide: Simultaneously, all phased-out creatures phase in and all creatures with phasing phase out.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIME_AND_TIDE, "Time and Tide", "{U}{U}").spell(
        vec![],
        Effect::PhaseInAndOut {
            phase_in: ObjectFilter::creature(),
            phase_out: Objects::Matching(ObjectFilter::creature().with_keyword(Keyword::Phasing)),
        },
    )
}
