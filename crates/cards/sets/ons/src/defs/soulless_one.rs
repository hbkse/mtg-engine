use crate::helpers::*;
use crate::ids::SOULLESS_ONE;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Soulless One: Soulless One's power and toughness are each equal to the number of Zombies on the battlefield plus the number of Zombie cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULLESS_ONE,
        "Soulless One",
        "{3}{B}",
        &["Zombie", "Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(power_and_toughness_equal(count(
        ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            of_type("Zombie"),
            ObjectFilter::card_in_graveyard().subtype("Zombie"),
        ]),
    )))
}
