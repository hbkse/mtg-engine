use crate::helpers::*;
use crate::ids::CREEPING_TRAILBLAZER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Creeping Trailblazer: Other Elementals you control get +1/+0.
// {2}{R}{G}: This creature gets +1/+1 until end of turn for each Elemental you control.
pub fn card() -> CardDefinition {
    let elementals = || ObjectFilter::permanent().subtype("Elemental").you_control();
    CardDefinition::creature(
        CREEPING_TRAILBLAZER,
        "Creeping Trailblazer",
        "{R}{G}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: elementals().other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}{G}")],
            vec![],
            // Rule 608.2h: the count is fixed as the ability resolves.
            Effect::Pump {
                what: Objects::This,
                power: count(elementals()),
                toughness: count(elementals()),
            },
        )
        .with_text(
            "{2}{R}{G}: This creature gets +1/+1 until end of turn for each Elemental you control.",
        ),
    )
}
