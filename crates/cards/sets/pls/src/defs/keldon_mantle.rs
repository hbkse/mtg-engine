use crate::helpers::*;
use crate::ids::KELDON_MANTLE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Keldon Mantle: Enchant creature
// {B}: Regenerate enchanted creature.
// {R}: Enchanted creature gets +1/+0 until end of turn.
// {G}: Enchanted creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KELDON_MANTLE,
        "Keldon Mantle",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{B}: Regenerate enchanted creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: Enchanted creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::Trample),
        )
        .with_text("{G}: Enchanted creature gains trample until end of turn."),
    )
}
