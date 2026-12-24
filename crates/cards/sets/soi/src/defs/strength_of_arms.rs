use crate::helpers::*;
use crate::ids::STRENGTH_OF_ARMS;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Strength of Arms: Target creature gets +2/+2 until end of turn. If you control an Equipment, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRENGTH_OF_ARMS, "Strength of Arms", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Equipment")),
                Effect::create_tokens(token("soi", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            ),
        ]),
    )
}
