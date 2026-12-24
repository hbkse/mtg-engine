use crate::helpers::*;
use crate::ids::ICEBERG;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Iceberg: This enchantment enters with X ice counters on it.
// {3}: Put an ice counter on this enchantment.
// Remove an ice counter from this enchantment: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ICEBERG, "Iceberg", "{X}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("ice"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                put_counters(Objects::This, named("ice"), 1),
            )
            .with_text("{3}: Put an ice counter on this enchantment."),
        )
        .with_ability(mana_ability(
            vec![Cost::RemoveCounters {
                counter: named("ice"),
                count: 1,
            }],
            Effect::add_mana(ManaType::Colorless),
        ))
}
