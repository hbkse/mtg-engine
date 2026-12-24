use crate::ids::RHOX_BODYGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rhox Bodyguard: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_BODYGUARD,
        "Rhox Bodyguard",
        "{3}{G}{W}",
        &["Rhino", "Monk", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
