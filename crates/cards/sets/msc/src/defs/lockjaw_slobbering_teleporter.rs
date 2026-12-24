use crate::helpers::*;
use crate::ids::LOCKJAW_SLOBBERING_TELEPORTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Lockjaw, Slobbering Teleporter: Vigilance
// At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put a +1/+1 counter on Lockjaw. When you do, Lockjaw and up to one other target creature you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOCKJAW_SLOBBERING_TELEPORTER, "Lockjaw, Slobbering Teleporter", "{1}{U}", &["Inhuman", "Dog", "Hero"], 1, 1)
.legendary()
.with_keywords(&[Keyword::Vigilance])
.with_ability(Ability::triggered_if(
    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
    vec![],
    Effect::seq(vec![
        Effect::plus_one_counters_on_self(1).named("counters"),
        // Rule 603.12: only if the counter was put.
        Effect::when(
            Condition::AmountAtLeast { amount: Amount::named("counters"), n: 1 },
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(creatures_you_control()).other().optional()],
                effect: Box::new(Effect::seq(vec![
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ])),
            },
        ),
    ]),
).with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put a +1/+1 counter on Lockjaw. When you do, Lockjaw and up to one other target creature you control can't be blocked this turn."))
}
