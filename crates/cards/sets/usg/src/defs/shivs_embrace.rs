use crate::helpers::*;
use crate::ids::SHIVS_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shiv's Embrace: Enchant creature
// Enchanted creature gets +2/+2 and has flying.
// {R}: Enchanted creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHIVS_EMBRACE,
        "Shiv's Embrace",
        "{2}{R}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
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
}
