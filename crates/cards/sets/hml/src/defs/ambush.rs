use crate::ids::AMBUSH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ambush: Blocking creatures gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AMBUSH, "Ambush", "{3}{R}").spell(
        vec![],
        Effect::gain_keyword(
            Objects::Matching(ObjectFilter::creature().is_blocking()),
            Keyword::FirstStrike,
        ),
    )
}
