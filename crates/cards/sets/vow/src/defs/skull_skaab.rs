use crate::helpers::*;
use crate::ids::SKULL_SKAAB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skull Skaab: Exploit (When this creature enters, you may sacrifice a creature.)
// Whenever a creature you control exploits a nontoken creature, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULL_SKAAB, "Skull Skaab", "{U}{B}", &["Zombie"], 2, 2)
        .with_ability(Ability::exploit())
        // Rule 702.110b.
        .with_ability(
            Ability::triggered(
                Trigger::creature_exploits(
                    creatures_you_control(),
                    ObjectFilter::creature().token(false),
                ),
                vec![],
                Effect::create_tokens(token("vow", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("Whenever a creature you control exploits a nontoken creature, create a 2/2 black Zombie creature token."),
        )
}
