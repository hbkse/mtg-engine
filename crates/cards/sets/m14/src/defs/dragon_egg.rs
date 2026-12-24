use crate::helpers::*;
use crate::ids::DRAGON_EGG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dragon Egg: Defender
// When this creature dies, create a 2/2 red Dragon creature token with flying and "{R}: This token gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_EGG,
        "Dragon Egg",
        "{2}{R}",
        &["Dragon", "Egg"],
        0,
        2,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(token("m14", token_ids::DRAGON_2_2_RED), 1),
        )
        .with_text("When this creature dies, create a 2/2 red Dragon creature token with flying and \"{R}: This token gets +1/+0 until end of turn.\""),
    )
}
