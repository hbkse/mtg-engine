use crate::ids::ETERNAL_SKYLORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Eternal Skylord: When this creature enters, amass Zombies 2.
// Zombie tokens you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETERNAL_SKYLORD,
        "Eternal Skylord",
        "{4}{U}",
        &["Zombie", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 2))
            .with_text("When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)"),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .you_control()
            .token(true)
            .subtype("Zombie"),
        Keyword::Flying,
    ))
}
