use crate::helpers::*;
use crate::ids::DREADHORDE_TWINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dreadhorde Twins: When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
// Zombie tokens you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREADHORDE_TWINS,
        "Dreadhorde Twins",
        "{3}{R}",
        &["Zombie", "Jackal", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::amass_you("Zombie", 2))
            .with_text("When this creature enters, amass Zombies 2."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().token(true).subtype("Zombie"),
        Keyword::Trample,
    ))
}
