use crate::helpers::*;
use crate::ids::BITTERBLOOM_BEARER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Bitterbloom Bearer: Flash
// Flying
// At the beginning of your upkeep, you lose 1 life and create a 1/1 blue and black Faerie creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BITTERBLOOM_BEARER,
        "Bitterbloom Bearer",
        "{B}{B}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::create_tokens(token("ecl", token_ids::FAERIE_1_1_BLUE_BLACK), 1),
            ]),
        )
        .with_text("At the beginning of your upkeep, you lose 1 life and create a 1/1 blue and black Faerie creature token with flying."),
    )
}
