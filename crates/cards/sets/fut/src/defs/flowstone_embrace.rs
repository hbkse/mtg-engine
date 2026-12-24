use crate::ids::FLOWSTONE_EMBRACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flowstone Embrace: Enchant creature
// {T}: Enchanted creature gets +2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLOWSTONE_EMBRACE,
        "Flowstone Embrace",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: mtg_engine_core::effect::Amount::Fixed(2),
                toughness: mtg_engine_core::effect::Amount::Fixed(-2),
            },
        )
        .with_text("{T}: Enchanted creature gets +2/-2 until end of turn."),
    )
}
