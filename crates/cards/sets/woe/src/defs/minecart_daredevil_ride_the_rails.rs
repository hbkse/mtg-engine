use crate::ids::MINECART_DAREDEVIL_RIDE_THE_RAILS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Minecart Daredevil:
// // Ride the Rails: Target creature gets +2/+1 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINECART_DAREDEVIL_RIDE_THE_RAILS,
        "Minecart Daredevil",
        "{2}{R}",
        &["Dwarf", "Knight"],
        4,
        2,
    )
    .with_adventure(
        CardDefinition::instant(
            MINECART_DAREDEVIL_RIDE_THE_RAILS,
            "Ride the Rails",
            "{1}{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 1)),
    )
}
