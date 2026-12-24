use crate::ids::INVADING_MANTICORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Invading Manticore: When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVADING_MANTICORE,
        "Invading Manticore",
        "{5}{R}",
        &["Zombie", "Manticore"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 2))
            .with_text("When this creature enters, amass Zombies 2."),
    )
}
