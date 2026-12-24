use crate::helpers::*;
use crate::ids::NESTING_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nesting Dragon: Flying
// Landfall — Whenever a land you control enters, create a 0/2 red Dragon Egg creature token with defender and "When this token dies, create a 2/2 red Dragon creature token with flying and '{R}: This token gets +1/+0 until end of turn.'"
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESTING_DRAGON, "Nesting Dragon", "{3}{R}{R}", &["Dragon"], 5, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::create_tokens(token("cmm", token_ids::DRAGON_EGG), 1),
            )
            .with_text("Landfall — Whenever a land you control enters, create a 0/2 red Dragon Egg creature token with defender and \"When this token dies, create a 2/2 red Dragon creature token with flying and '{R}: This token gets +1/+0 until end of turn.'\""),
        )
}
