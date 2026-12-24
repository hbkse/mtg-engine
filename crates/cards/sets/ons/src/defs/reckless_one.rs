use crate::helpers::*;
use crate::ids::RECKLESS_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Reckless One: Haste
// Reckless One's power and toughness are each equal to the number of Goblins on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_ONE,
        "Reckless One",
        "{3}{R}",
        &["Goblin", "Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Haste])
    .with_ability(power_and_toughness_equal(number_of("Goblin")))
}
