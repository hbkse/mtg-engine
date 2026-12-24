use crate::helpers::*;
use crate::ids::SKYCLAVE_PICK_AXE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Skyclave Pick-Axe: When this Equipment enters, attach it to target creature you control.
// Landfall — Whenever a land you control enters, equipped creature gets +2/+2 until end of turn.
// Equip {2}{G}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SKYCLAVE_PICK_AXE, "Skyclave Pick-Axe", "{G}", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Pump {
                    what: Objects::Attached,
                    power: mtg_engine_core::effect::Amount::Fixed(2),
                    toughness: mtg_engine_core::effect::Amount::Fixed(2),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, equipped creature gets +2/+2 until end of turn."),
        )
}
