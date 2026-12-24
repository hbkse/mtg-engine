use crate::ids::PENDELHAVEN_ELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pendelhaven Elder: {T}: Each 1/1 creature you control gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PENDELHAVEN_ELDER,
        "Pendelhaven Elder",
        "{1}{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Rule 611.2c: the set is fixed as it resolves.
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .min_power(1)
                        .max_power(1)
                        .min_toughness(1)
                        .max_toughness(1),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("{T}: Each 1/1 creature you control gets +1/+2 until end of turn."),
    )
}
