use crate::helpers::*;
use crate::ids::FIRE_NATION_WARSHIP;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;

// Fire Nation Warship: Reach
// When this Vehicle dies, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIRE_NATION_WARSHIP, "Fire Nation Warship", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_dies(create_clue())
                .with_text("When this Vehicle dies, create a Clue token."),
        )
        .with_ability(Ability::crew(2))
}
