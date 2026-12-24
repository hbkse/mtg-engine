use crate::ids::CRIMSON_FLEET_COMMODORE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Crimson Fleet Commodore: Trample
// When this creature enters, you become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_FLEET_COMMODORE,
        "Crimson Fleet Commodore",
        "{3}{R}",
        &["Ogre", "Pirate"],
        5,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
}
