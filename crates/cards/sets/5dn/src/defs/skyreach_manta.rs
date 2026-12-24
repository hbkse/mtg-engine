use crate::ids::SKYREACH_MANTA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Skyreach Manta: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYREACH_MANTA, "Skyreach Manta", "{5}", &["Fish"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .sunburst()
}
