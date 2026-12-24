use crate::helpers::*;
use crate::ids::BRINDLE_SHOAT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brindle Shoat: When this creature dies, create a 3/3 green Boar creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINDLE_SHOAT, "Brindle Shoat", "{1}{G}", &["Boar"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(token("2x2", token_ids::BOAR_3_3_GREEN), 1),
            )
            .with_text("When this creature dies, create a 3/3 green Boar creature token."),
        )
}
