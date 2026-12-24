use crate::helpers::*;
use crate::ids::TIMBERMAW_LARVA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Timbermaw Larva: Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest you control.
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::creature(
        TIMBERMAW_LARVA,
        "Timbermaw Larva",
        "{3}{G}",
        &["Beast"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: forests(),
                toughness: forests(),
            },
        )
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest you control."),
    )
}
