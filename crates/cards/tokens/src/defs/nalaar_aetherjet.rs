use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

/// "An X/X colorless Vehicle artifact token named Nalaar Aetherjet with
/// flying and crew 2": the effect that creates it sets its size (rule 111.4;
/// `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Nalaar Aetherjet", &["Vehicle"])
        .with_pt(0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::crew(2))
}
