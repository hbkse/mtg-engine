use crate::helpers::*;
use crate::ids::FUNGAL_INFECTION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fungal Infection: Target creature gets -1/-1 until end of turn. Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUNGAL_INFECTION, "Fungal Infection", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -1, -1),
            Effect::create_tokens(token("dom", token_ids::SAPROLING), 1),
        ]),
    )
}
