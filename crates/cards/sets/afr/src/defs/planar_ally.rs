use crate::ids::PLANAR_ALLY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Planar Ally: Flying
// Whenever this creature attacks, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLANAR_ALLY, "Planar Ally", "{3}{W}{W}", &["Angel"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_attacks(Effect::venture())
                .with_text("Whenever this creature attacks, venture into the dungeon."),
        )
}
