use crate::helpers::*;
use crate::ids::MIRKWOOD_MEDITATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Mirkwood Meditator: Landfall — Whenever a land you control enters, you may have this creature's base power and toughness become 4/2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRKWOOD_MEDITATOR,
        "Mirkwood Meditator",
        "{2}{U}",
        &["Elf", "Druid"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::set_base_power_toughness(Objects::This, Amount::Fixed(4), Amount::Fixed(2), true)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may have this creature's base power and toughness become 4/2 until end of turn."),
    )
}
