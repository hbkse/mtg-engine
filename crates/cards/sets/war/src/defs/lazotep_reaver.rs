use crate::ids::LAZOTEP_REAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lazotep Reaver: When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZOTEP_REAVER,
        "Lazotep Reaver",
        "{1}{B}",
        &["Zombie", "Beast"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 1))
            .with_text("When this creature enters, amass Zombies 1."),
    )
}
