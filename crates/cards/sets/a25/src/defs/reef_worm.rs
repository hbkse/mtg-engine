use crate::helpers::*;
use crate::ids::REEF_WORM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reef Worm: When this creature dies, create a 3/3 blue Fish creature token with "When this token dies, create a 6/6 blue Whale creature token with 'When this token dies, create a 9/9 blue Kraken creature token.'"
pub fn card() -> CardDefinition {
    CardDefinition::creature(REEF_WORM, "Reef Worm", "{3}{U}", &["Worm"], 0, 1).with_ability(
        Ability::when_dies(Effect::create_tokens(token("mh3", token_ids::FISH_3_3_BLUE), 1))
            .with_text("When this creature dies, create a 3/3 blue Fish creature token with \"When this token dies, create a 6/6 blue Whale creature token with 'When this token dies, create a 9/9 blue Kraken creature token.'\""),
    )
}
