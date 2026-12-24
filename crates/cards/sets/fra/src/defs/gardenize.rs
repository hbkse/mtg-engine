use crate::ids::GARDENIZE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Gardenize: Whenever a creature you control dies, put a charge counter on this enchantment.
// At the beginning of your first main phase, add {G} for each charge counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GARDENIZE, "Gardenize", "{1}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_control()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::Named("charge".into()),
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever a creature you control dies, put a charge counter on this enchantment.",
            ),
        )
        .with_ability(
            // Rule 505.1a: the first main phase is the precombat one.
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Green],
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::Named("charge".into())),
                    },
                }),
            )
            .with_text("At the beginning of your first main phase, add {G} for each charge counter on this enchantment."),
        )
}
