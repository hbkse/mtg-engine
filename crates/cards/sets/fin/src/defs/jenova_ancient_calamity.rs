use crate::helpers::*;
use crate::ids::JENOVA_ANCIENT_CALAMITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Jenova, Ancient Calamity: At the beginning of combat on your turn, put a number of +1/+1 counters equal to Jenova's power on up to one other target creature. That creature becomes a Mutant in addition to its other types.
// Whenever a Mutant you control dies during your turn, you draw cards equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENOVA_ANCIENT_CALAMITY,
        "Jenova, Ancient Calamity",
        "{2}{B}{G}",
        &["Alien"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().other().optional()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
                // Rule 205.1b: a subtype in addition to its other types.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(
                        mtg_engine_core::effect::CharacteristicChanges {
                            add_subtypes: vec!["Mutant".into()],
                            ..Default::default()
                        },
                    ),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, put a number of +1/+1 counters equal to Jenova's power on up to one other target creature. That creature becomes a Mutant in addition to its other types."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Mutant")),
            Condition::YourTurn,
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                // Rule 603.10a: its power as it last existed.
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a Mutant you control dies during your turn, you draw cards equal to its power."),
    )
}
