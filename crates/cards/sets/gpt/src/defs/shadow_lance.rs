use crate::helpers::*;
use crate::ids::SHADOW_LANCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shadow Lance: Enchant creature
// Enchanted creature has first strike.
// {1}{B}: Enchanted creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHADOW_LANCE,
        "Shadow Lance",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: mtg_engine_core::effect::Amount::Fixed(2),
                toughness: mtg_engine_core::effect::Amount::Fixed(2),
            },
        )
        .with_text("{1}{B}: Enchanted creature gets +2/+2 until end of turn."),
    )
}
