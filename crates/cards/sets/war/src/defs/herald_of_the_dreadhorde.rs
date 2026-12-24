use crate::ids::HERALD_OF_THE_DREADHORDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Herald of the Dreadhorde: When this creature dies, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_THE_DREADHORDE,
        "Herald of the Dreadhorde",
        "{3}{B}",
        &["Zombie", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::amass_you("Zombie", 2))
            .with_text("When this creature dies, amass Zombies 2."),
    )
}
