use crate::helpers::*;
use crate::ids::NANTUKO_MENTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Nantuko Mentor: {2}{G}, {T}: Target creature gets +X/+X until end of turn, where X is that creature's power.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Power,
    };
    CardDefinition::creature(NANTUKO_MENTOR, "Nantuko Mentor", "{2}{G}", &["Insect", "Druid"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{2}{G}"), Cost::Tap], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: x(), toughness: x() }).with_text("{2}{G}, {T}: Target creature gets +X/+X until end of turn, where X is that creature's power."))
}
