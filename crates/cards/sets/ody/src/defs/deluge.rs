use crate::ids::DELUGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deluge: Tap all creatures without flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DELUGE, "Deluge", "{2}{U}").spell(
        vec![],
        Effect::Tap(Objects::Matching(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
        )),
    )
}
