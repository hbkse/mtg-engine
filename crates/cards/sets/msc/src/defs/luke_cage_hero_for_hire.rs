use crate::helpers::*;
use crate::ids::LUKE_CAGE_HERO_FOR_HIRE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Luke Cage, Hero for Hire: Trample
// At the beginning of combat on your turn, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUKE_CAGE_HERO_FOR_HIRE,
        "Luke Cage, Hero for Hire",
        "{2}{R}{R}",
        &["Human", "Mercenary", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::create_tokens(token("msc", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of combat on your turn, create a Treasure token."),
    )
}
