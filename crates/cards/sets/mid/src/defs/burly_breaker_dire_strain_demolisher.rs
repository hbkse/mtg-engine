use crate::ids::BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Burly Breaker: Ward {1}
// Daybound
// // Dire-Strain Demolisher: Ward {3}
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER,
        "Burly Breaker",
        "{3}{G}{G}",
        &["Human", "Werewolf"],
        6,
        5,
    )
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER,
            "Dire-Strain Demolisher",
            "",
            &["Werewolf"],
            8,
            7,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::ward("{3}", 0))
        .with_ability(Ability::nightbound()),
    )
}
