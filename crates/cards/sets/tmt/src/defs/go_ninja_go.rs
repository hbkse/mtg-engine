use crate::helpers::*;
use crate::ids::GO_NINJA_GO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Go Ninja Go: Choose one or both —
// • Exile target creature you control, then return it to the battlefield under its owner's control.
// • Go Ninja Go deals damage equal to the greatest power among creatures you control to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GO_NINJA_GO, "Go Ninja Go", "{R}{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::GreatestPower,
                        },
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
