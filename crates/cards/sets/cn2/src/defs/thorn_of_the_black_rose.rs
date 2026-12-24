use crate::ids::THORN_OF_THE_BLACK_ROSE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Thorn of the Black Rose: Deathtouch
// When this creature enters, you become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORN_OF_THE_BLACK_ROSE,
        "Thorn of the Black Rose",
        "{3}{B}",
        &["Human", "Assassin"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
}
