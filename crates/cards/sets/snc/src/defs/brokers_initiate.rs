use crate::helpers::*;
use crate::ids::BROKERS_INITIATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Brokers Initiate: {4}{G/U}: This creature has base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROKERS_INITIATE,
        "Brokers Initiate",
        "{W}",
        &["Cat", "Citizen"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G/U}")],
            vec![],
            Effect::set_base_power_toughness(
                Objects::This,
                Amount::Fixed(5),
                Amount::Fixed(5),
                true,
            ),
        )
        .with_text("{4}{G/U}: This creature has base power and toughness 5/5 until end of turn."),
    )
}
