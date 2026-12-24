use crate::ids::CITADEL_SIEGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Citadel Siege: As this enchantment enters, choose Khans or Dragons.
// • Khans — At the beginning of combat on your turn, put two +1/+1 counters on target creature you control.
// • Dragons — At the beginning of combat on each opponent's turn, tap target creature that player controls.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CITADEL_SIEGE, "Citadel Siege", "{2}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                        vec![TargetSpec::creature().you_control()],
                        Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(2),
                        },
                    )
                    .with_text("At the beginning of combat on your turn, put two +1/+1 counters on target creature you control."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::step_begins(Step::BeginningOfCombat, Who::Opponent),
                        vec![TargetSpec::object(
                            ObjectFilter::creature().triggering_player_controls(),
                        )],
                        Effect::Tap(Objects::Target(0)),
                    )
                    .with_text("At the beginning of combat on each opponent's turn, tap target creature that player controls."),
                ),
            },
        ))
}
