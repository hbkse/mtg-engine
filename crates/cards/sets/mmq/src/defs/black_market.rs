use crate::helpers::*;
use crate::ids::BLACK_MARKET;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Black Market: Whenever a creature dies, put a charge counter on this enchantment.
// At the beginning of your first main phase, add {B} for each charge counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLACK_MARKET, "Black Market", "{3}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever a creature dies, put a charge counter on this enchantment."),
        )
        .with_ability(
            // Rule 505.1a: the first main phase is the precombat one.
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Black],
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                }),
            )
            .with_text("At the beginning of your first main phase, add {B} for each charge counter on this enchantment."),
        )
}
