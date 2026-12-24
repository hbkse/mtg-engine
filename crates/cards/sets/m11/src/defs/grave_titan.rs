use crate::helpers::*;
use crate::ids::GRAVE_TITAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grave Titan: Deathtouch
// Whenever this creature enters or attacks, create two 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVE_TITAN, "Grave Titan", "{4}{B}{B}", &["Giant"], 6, 6)
        .with_keywords(&[Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::create_tokens(token("m11", token_ids::ZOMBIE_2_2_BLACK), 2),
            )
            .with_text("Whenever this creature enters or attacks, create two 2/2 black Zombie creature tokens."),
        )
}
