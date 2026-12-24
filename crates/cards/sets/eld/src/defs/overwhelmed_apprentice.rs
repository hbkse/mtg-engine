use crate::ids::OVERWHELMED_APPRENTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Overwhelmed Apprentice: When this creature enters, each opponent mills two cards. Then you scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERWHELMED_APPRENTICE,
        "Overwhelmed Apprentice",
        "{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(2),
            },
            Effect::scry(2),
        ]))
        .with_text("When this creature enters, each opponent mills two cards. Then you scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)"),
    )
}
