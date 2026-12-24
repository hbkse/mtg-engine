use crate::ids::WIND_SAIL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wind Sail: One or two target creatures gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WIND_SAIL, "Wind Sail", "{1}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature()),
            TargetSpec::object(ObjectFilter::creature()).optional(),
        ],
        Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
    )
}
