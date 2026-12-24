use crate::helpers::*;
use crate::ids::BELBES_ARMOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Belbe's Armor: {X}, {T}: Target creature gets -X/+X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BELBES_ARMOR, "Belbe's Armor", "{3}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::X,
            },
        )
        .with_text("{X}, {T}: Target creature gets -X/+X until end of turn."),
    )
}
