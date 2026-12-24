use crate::helpers::*;
use crate::ids::PENUMBRA_BOBCAT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Penumbra Bobcat: When this creature dies, create a 2/1 black Cat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PENUMBRA_BOBCAT, "Penumbra Bobcat", "{2}{G}", &["Cat"], 2, 1)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(
                token("apc", token_ids::CAT_2_1_BLACK),
                1,
            ))
            .with_text("When this creature dies, create a 2/1 black Cat creature token."),
        )
}
