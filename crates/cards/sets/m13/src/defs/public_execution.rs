use crate::ids::PUBLIC_EXECUTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Public Execution: Destroy target creature an opponent controls. Each other creature that player controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUBLIC_EXECUTION, "Public Execution", "{5}{B}").spell(
        vec![TargetSpec::creature().opponent_controls()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // "That player" is the target's controller, as it last existed
            // if it was destroyed (rule 608.2h).
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .controlled_by_target_or_its_controller(0)
                        .other_than_target(0),
                ),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(0),
            },
        ]),
    )
}
