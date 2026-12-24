use crate::helpers::*;
use crate::ids::VENTIFACT_BOTTLE;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Ventifact Bottle: {X}{1}, {T}: Put X charge counters on this artifact. Activate only as a sorcery.
// At the beginning of your first main phase, if this artifact has a charge counter on it, tap it and remove all charge counters from it. Add {C} for each charge counter removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VENTIFACT_BOTTLE, "Ventifact Bottle", "{3}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{X}{1}"), Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: Amount::X,
                },
            )
            .with_text("{X}{1}, {T}: Put X charge counters on this artifact. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_counter(named("charge")),
                },
                vec![],
                Effect::seq(vec![
                    Effect::Tap(Objects::This),
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: named("charge"),
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("charge")),
                        },
                    }
                    .named("removed"),
                    Effect::produce(ManaProduce::ChoiceCounted {
                        options: vec![ManaType::Colorless],
                        count: Amount::named("removed"),
                    }),
                ]),
            )
            .with_text("At the beginning of your first main phase, if this artifact has a charge counter on it, tap it and remove all charge counters from it. Add {C} for each charge counter removed this way."),
        )
}
