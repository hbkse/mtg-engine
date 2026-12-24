use crate::helpers::*;
use crate::ids::RECKLESS_AMPLIMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Reckless Amplimancer: {4}{G}: Double this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_AMPLIMANCER,
        "Reckless Amplimancer",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}")],
            vec![],
            Effect::double_power_toughness(Objects::This),
        )
        .with_text("{4}{G}: Double this creature's power and toughness until end of turn."),
    )
}
