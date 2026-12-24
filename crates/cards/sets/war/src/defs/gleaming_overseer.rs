use crate::ids::GLEAMING_OVERSEER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gleaming Overseer: When this creature enters, amass Zombies 1.
// Zombie tokens you control have hexproof and menace.
pub fn card() -> CardDefinition {
    let zombie_tokens = || {
        ObjectFilter::creature()
            .you_control()
            .token(true)
            .subtype("Zombie")
    };
    CardDefinition::creature(
        GLEAMING_OVERSEER,
        "Gleaming Overseer",
        "{1}{U}{B}",
        &["Zombie", "Wizard"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 1))
            .with_text("When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)"),
    )
    .with_ability(Ability::grant(zombie_tokens(), Keyword::Hexproof))
    .with_ability(Ability::grant(zombie_tokens(), Keyword::Menace))
}
