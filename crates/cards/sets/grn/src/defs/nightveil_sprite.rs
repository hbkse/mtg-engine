use crate::ids::NIGHTVEIL_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nightveil Sprite: Flying
// Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTVEIL_SPRITE,
        "Nightveil Sprite",
        "{1}{U}",
        &["Faerie", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::surveil(1))
            .with_text("Whenever this creature attacks, surveil 1."),
    )
}
