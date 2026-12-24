use crate::helpers::*;
use crate::ids::SERVO_EXHIBITION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Servo Exhibition: Create two 1/1 colorless Servo artifact creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SERVO_EXHIBITION, "Servo Exhibition", "{1}{W}").spell(
        vec![],
        Effect::create_tokens(token("kld", token_ids::SERVO), 2),
    )
}
