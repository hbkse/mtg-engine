use crate::helpers::*;
use crate::ids::OPEN_THE_GRAVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Open the Graves: Whenever a nontoken creature you control dies, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPEN_THE_GRAVES, "Open the Graves", "{3}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().token(false)),
            vec![],
            Effect::create_tokens(token("m19", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text(
            "Whenever a nontoken creature you control dies, create a 2/2 black Zombie creature token.",
        ),
    )
}
