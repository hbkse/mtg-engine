use crate::ids::AVEN_ETERNAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aven Eternal: Flying
// When this creature enters, amass Zombies 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_ETERNAL,
        "Aven Eternal",
        "{2}{U}",
        &["Zombie", "Bird", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 1))
            .with_text("When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)"),
    )
}
