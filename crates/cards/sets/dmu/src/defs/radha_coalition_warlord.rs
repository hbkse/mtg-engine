use crate::helpers::*;
use crate::ids::RADHA_COALITION_WARLORD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Radha, Coalition Warlord: Domain — Whenever Radha becomes tapped, another target creature you control gets +X/+X until end of turn, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADHA_COALITION_WARLORD,
        "Radha, Coalition Warlord",
        "{2}{R}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().you_control().other()],
            Effect::Pump {
                what: Objects::Target(0),
                power: domain(),
                toughness: domain(),
            },
        )
        .with_text("Domain — Whenever Radha becomes tapped, another target creature you control gets +X/+X until end of turn, where X is the number of basic land types among lands you control."),
    )
}
