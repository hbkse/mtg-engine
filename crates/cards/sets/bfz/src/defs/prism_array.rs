use crate::helpers::*;
use crate::ids::PRISM_ARRAY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prism Array: Converge — This enchantment enters with a crystal counter on it for each color of mana spent to cast it.
// Remove a crystal counter from this enchantment: Tap target creature.
// {W}{U}{B}{R}{G}: Scry 3.
pub fn card() -> CardDefinition {
    let crystal = || CounterKind::Named("crystal".into());
    CardDefinition::enchantment(PRISM_ARRAY, "Prism Array", "{4}{U}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: crystal(),
            count: colors_spent(),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: crystal(),
                    count: 1,
                }],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Remove a crystal counter from this enchantment: Tap target creature."),
        )
        .with_ability(
            Ability::activated(vec![mana("{W}{U}{B}{R}{G}")], vec![], Effect::scry(3))
                .with_text("{W}{U}{B}{R}{G}: Scry 3."),
        )
}
