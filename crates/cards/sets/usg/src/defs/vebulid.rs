use crate::helpers::*;
use crate::ids::VEBULID;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Vebulid: This creature enters with a +1/+1 counter on it.
// At the beginning of your upkeep, you may put a +1/+1 counter on this creature.
// When this creature attacks or blocks, destroy it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEBULID, "Vebulid", "{B}", &["Phyrexian", "Horror"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::plus_one_counters_on_self(1)),
                },
            )
            .with_text(
                "At the beginning of your upkeep, you may put a +1/+1 counter on this creature.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::This)),
            )
            .with_text("When this creature attacks or blocks, destroy it at end of combat."),
        )
}
