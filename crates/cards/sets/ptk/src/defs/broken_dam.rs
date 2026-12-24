use crate::ids::BROKEN_DAM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Broken Dam: Tap one or two target creatures without horsemanship.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BROKEN_DAM, "Broken Dam", "{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().without_keyword(Keyword::Horsemanship)),
            TargetSpec::object(ObjectFilter::creature().without_keyword(Keyword::Horsemanship))
                .optional(),
        ],
        Effect::Tap(Objects::EachTarget),
    )
}
