use crate::helpers::*;
use crate::ids::VERNAL_SOVEREIGN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vernal Sovereign: Whenever this creature enters or attacks, create a green and white Elemental creature token with "This token's power and toughness are each equal to the number of creatures you control."
pub fn card() -> CardDefinition {
    CardDefinition::creature(VERNAL_SOVEREIGN, "Vernal Sovereign", "{4}{G}{W}", &["Elemental", "Elk"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::create_tokens(token("clu", token_ids::ELEMENTAL_X_X_WHITE_GREEN), 1),
            )
            .with_text("Whenever this creature enters or attacks, create a green and white Elemental creature token with \"This token's power and toughness are each equal to the number of creatures you control.\""),
        )
}
