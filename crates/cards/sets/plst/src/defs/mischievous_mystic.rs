use crate::helpers::*;
use crate::ids::MISCHIEVOUS_MYSTIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mischievous Mystic: Flying. Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISCHIEVOUS_MYSTIC,
        "Mischievous Mystic",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::draws(Who::You, Some(2)),
        vec![],
        Effect::create_tokens(
            token("fdn", token_ids::FAERIE_1_1_BLUE_FLYING),
            1,
        ),
    ).with_text("Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with flying."))
}
