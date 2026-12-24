use crate::helpers::*;
use crate::ids::BROOD_BIRTHING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brood Birthing: If you control an Eldrazi Spawn, create three 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}." Otherwise, create one of those tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BROOD_BIRTHING, "Brood Birthing", "{1}{R}").spell(
        vec![],
        // Checked as it resolves (ruling).
        Effect::if_else(
            you_control_one(
                ObjectFilter::permanent()
                    .subtype("Eldrazi")
                    .with(Predicate::Subtype(vec!["Spawn".to_string()])),
            ),
            Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 3),
            Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 1),
        ),
    )
}
