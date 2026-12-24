use crate::helpers::*;
use crate::ids::SLUMBERING_KEEPGUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slumbering Keepguard: Whenever an enchantment you control enters, scry 1.
// {2}{W}: This creature gets +1/+1 until end of turn for each enchantment you control.
pub fn card() -> CardDefinition {
    let enchantments = || {
        ObjectFilter::permanent()
            .with_type(CardType::Enchantment)
            .you_control()
    };
    CardDefinition::creature(
        SLUMBERING_KEEPGUARD,
        "Slumbering Keepguard",
        "{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::enters(enchantments()), vec![], Effect::scry(1))
            .with_text("Whenever an enchantment you control enters, scry 1."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: count(enchantments()),
                toughness: count(enchantments()),
            },
        )
        .with_text(
            "{2}{W}: This creature gets +1/+1 until end of turn for each enchantment you control.",
        ),
    )
}
