use crate::helpers::*;
use crate::ids::SKITTERING_INVASION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Skittering Invasion: Create five 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKITTERING_INVASION, "Skittering Invasion", "{7}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        .spell(
            vec![],
            Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 5),
        )
}
