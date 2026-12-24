use crate::helpers::*;
use crate::ids::FLURRY_OF_HORNS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flurry of Horns: Create two 2/3 red Minotaur creature tokens with haste.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLURRY_OF_HORNS, "Flurry of Horns", "{4}{R}").spell(
        vec![],
        Effect::create_tokens(
            token("jou", token_ids::MINOTAUR).with_keywords(&[Keyword::Haste]),
            2,
        ),
    )
}
