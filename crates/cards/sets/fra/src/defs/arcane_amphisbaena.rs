use crate::ids::ARCANE_AMPHISBAENA;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arcane Amphisbaena: Deathtouch
// When this creature enters, empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCANE_AMPHISBAENA,
        "Arcane Amphisbaena",
        "{1}{G}",
        &["Snake"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::empower_jace(2))
            .with_text("When this creature enters, empower Jace 2."),
    )
}
