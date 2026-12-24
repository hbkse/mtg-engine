use crate::helpers::*;
use crate::ids::MARTYR_OF_DUSK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Martyr of Dusk: When this creature dies, create a 1/1 white Vampire creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARTYR_OF_DUSK,
        "Martyr of Dusk",
        "{1}{W}",
        &["Vampire", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(token("rix", token_ids::VAMPIRE_1_1_WHITE), 1),
        )
        .with_text(
            "When this creature dies, create a 1/1 white Vampire creature token with lifelink.",
        ),
    )
}
