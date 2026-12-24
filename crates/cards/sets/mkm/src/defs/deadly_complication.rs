use crate::helpers::*;
use crate::ids::DEADLY_COMPLICATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadly Complication: Choose one or both —
// • Destroy target creature.
// • Put a +1/+1 counter on target suspected creature you control. You may have it become no longer suspected.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADLY_COMPLICATION, "Deadly Complication", "{1}{B}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().you_control().suspected(true),
                    )],
                    Effect::seq(vec![
                        plus_one_counter(Objects::Target(0)),
                        Effect::Optional {
                            effect: Box::new(Effect::Suspect {
                                what: Objects::Target(0),
                                suspected: false,
                            }),
                        },
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
}
