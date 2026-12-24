use crate::helpers::*;
use crate::ids::VIZIER_OF_THE_SCORPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vizier of the Scorpion: When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
// Zombie tokens you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_THE_SCORPION,
        "Vizier of the Scorpion",
        "{2}{B}",
        &["Zombie", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 1))
            .with_text("When this creature enters, amass Zombies 1."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().token(true).subtype("Zombie"),
        Keyword::Deathtouch,
    ))
}
