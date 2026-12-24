use crate::helpers::*;
use crate::ids::MOLTEN_RAVAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Molten Ravager: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTEN_RAVAGER,
        "Molten Ravager",
        "{2}{R}",
        &["Elemental"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
