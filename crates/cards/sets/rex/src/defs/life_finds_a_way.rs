use crate::helpers::*;
use crate::ids::LIFE_FINDS_A_WAY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Life Finds a Way: Whenever a nontoken creature you control with power 4 or greater enters, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFE_FINDS_A_WAY, "Life Finds a Way", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false).min_power(4)),
            vec![],
            Effect::populate(),
        )
        .with_text(
            "Whenever a nontoken creature you control with power 4 or greater enters, populate.",
        ),
    )
}
