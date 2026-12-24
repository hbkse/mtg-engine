use crate::ids::MANA_DRAIN;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Mana Drain: Counter target spell. At the beginning of your next main phase, add an amount of {C} equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MANA_DRAIN, "Mana Drain", "{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::SetX(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
            Effect::counter(0),
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                    Trigger::step_begins(Step::PrecombatMain, Who::You),
                    Trigger::step_begins(Step::PostcombatMain, Who::You),
                ]))),
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Colorless],
                    count: Amount::X,
                }),
            ),
        ]),
    )
}
