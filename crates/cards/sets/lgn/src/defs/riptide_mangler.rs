use crate::helpers::*;
use crate::ids::RIPTIDE_MANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riptide Mangler: {1}{U}: This creature's base power becomes equal to target creature's power. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_MANGLER,
        "Riptide Mangler",
        "{1}{U}",
        &["Beast"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::creature()],
            Effect::set_base_power(
                Objects::This,
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
                false,
            ),
        )
        .with_text("{1}{U}: This creature's base power becomes equal to target creature's power."),
    )
}
