use crate::helpers::*;
use crate::ids::HEEDLESS_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Heedless One: Trample
// Heedless One's power and toughness are each equal to the number of Elves on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEEDLESS_ONE,
        "Heedless One",
        "{3}{G}",
        &["Elf", "Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    .with_ability(power_and_toughness_equal(number_of("Elf")))
}
