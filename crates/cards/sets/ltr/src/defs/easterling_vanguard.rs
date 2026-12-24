use crate::ids::EASTERLING_VANGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Easterling Vanguard: When this creature dies, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EASTERLING_VANGUARD,
        "Easterling Vanguard",
        "{1}{B}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::amass_you("Orc", 1))
            .with_text("When this creature dies, amass Orcs 1."),
    )
}
