use crate::ids::HEADLONG_RUSH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Headlong Rush: Attacking creatures gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEADLONG_RUSH, "Headlong Rush", "{1}{R}").spell(
        vec![],
        Effect::gain_keyword(
            Objects::Matching(ObjectFilter::creature().attacking()),
            Keyword::FirstStrike,
        ),
    )
}
