use crate::ids::GRIM_INITIATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Grim Initiate: First strike
// When this creature dies, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_INITIATE,
        "Grim Initiate",
        "{R}",
        &["Zombie", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::when_dies(Effect::amass_you("Zombie", 1))
            .with_text("When this creature dies, amass Zombies 1."),
    )
}
