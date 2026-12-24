use crate::helpers::*;
use crate::ids::GO_NUTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Go Nuts!: Teamwork 3 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 3 or more.)
// Choose one. If this spell was cast using teamwork, choose both instead.
// • Put a +1/+1 counter on target creature.
// • Target creature you control fights target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GO_NUTS, "Go Nuts!", "{G}")
        .with_ability(Ability::teamwork(3))
        .modal(vec![
            (vec![TargetSpec::creature()], plus_counter(0)),
            (
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::creature().opponent_controls(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ),
        ])
        .choosing_with_teamwork(2)
}
