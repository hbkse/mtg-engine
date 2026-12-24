use crate::helpers::*;
use crate::ids::FILIGREE_CRAWLER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Filigree Crawler: When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FILIGREE_CRAWLER, "Filigree Crawler", "{4}", &["Insect"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(token("aer", token_ids::THOPTER_1_1_COLORLESS), 1))
                .with_text("When this creature dies, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
}
