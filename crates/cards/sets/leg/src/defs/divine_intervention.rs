use crate::ids::DIVINE_INTERVENTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Divine Intervention: This enchantment enters with two intervention counters on it.
// At the beginning of your upkeep, remove an intervention counter from this enchantment.
// When you remove the last intervention counter from this enchantment, the game is a draw.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DIVINE_INTERVENTION, "Divine Intervention", "{6}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: intervention(),
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: intervention(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, remove an intervention counter from this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_remove_last_counter(ObjectFilter::attached_self(), intervention()),
                vec![],
                Effect::DrawGame,
            )
            .with_text("When you remove the last intervention counter from this enchantment, the game is a draw."),
        )
}

fn intervention() -> CounterKind {
    CounterKind::Named("intervention".into())
}
