use crate::helpers::ice_age::snow_land;
use crate::ids::KARPLUSAN_GIANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Karplusan Giant: Tap an untapped snow land you control: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARPLUSAN_GIANT,
        "Karplusan Giant",
        "{6}{R}",
        &["Giant"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                snow_land().you_control().tapped(false),
                1,
            )],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text(
            "Tap an untapped snow land you control: This creature gets +1/+1 until end of turn.",
        ),
    )
}
