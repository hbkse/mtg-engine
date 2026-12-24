use crate::helpers::*;
use crate::ids::PRIEST_OF_THE_BLOOD_RITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Priest of the Blood Rite: When this creature enters, create a 5/5 black Demon creature token with flying.
// At the beginning of your upkeep, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_THE_BLOOD_RITE,
        "Priest of the Blood Rite",
        "{3}{B}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ori", token_ids::DEMON_5_5_BLACK),
            1,
        ))
        .with_text(
            "When this creature enters, create a 5/5 black Demon creature token with flying.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(2, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 2 life."),
    )
}
