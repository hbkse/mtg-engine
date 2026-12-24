use crate::ids::HOUR_OF_RECKONING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hour of Reckoning: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy all nontoken creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOUR_OF_RECKONING, "Hour of Reckoning", "{4}{W}{W}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().token(false))),
        )
}
