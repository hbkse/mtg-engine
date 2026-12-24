use crate::helpers::*;
use crate::ids::ZENDIKARS_ROIL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Zendikar's Roil: Landfall — Whenever a land you control enters, create a 2/2 green Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ZENDIKARS_ROIL, "Zendikar's Roil", "{3}{G}{G}").with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("ori", token_ids::ELEMENTAL_2_2_GREEN), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 2/2 green Elemental creature token."),
    )
}
