use crate::helpers::*;
use crate::ids::POWER_ARMOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Power Armor: Domain — {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POWER_ARMOR, "Power Armor", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: domain(),
                toughness: domain(),
            },
        )
        .with_text("Domain — {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among lands you control."),
    )
}
