use crate::helpers::*;
use crate::ids::WRIGGLING_GRUB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wriggling Grub: When this creature dies, create two 1/1 black and green Worm creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WRIGGLING_GRUB, "Wriggling Grub", "{1}{B}", &["Worm"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(token("j25", token_ids::WORM_1_1_BLACK_GREEN), 2),
            )
            .with_text(
                "When this creature dies, create two 1/1 black and green Worm creature tokens.",
            ),
        )
}
