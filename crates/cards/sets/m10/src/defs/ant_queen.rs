use crate::helpers::*;
use crate::ids::ANT_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ant Queen: {1}{G}: Create a 1/1 green Insect creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANT_QUEEN, "Ant Queen", "{3}{G}{G}", &["Insect"], 5, 5).with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::create_tokens(token("m10", token_ids::INSECT_1_1_GREEN), 1),
        )
        .with_text("{1}{G}: Create a 1/1 green Insect creature token."),
    )
}
