use crate::helpers::*;
use crate::ids::SLUDGE_MONSTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sludge Monster: Whenever this creature enters or attacks, put a slime counter on up to one other target creature.
// Non-Horror creatures with slime counters on them lose all abilities and have base power and toughness 2/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLUDGE_MONSTER, "Sludge Monster", "{3}{U}{U}", &["Horror"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
                put_counters(Objects::Target(0), named("slime"), 1),
            )
            .with_text("Whenever this creature enters or attacks, put a slime counter on up to one other target creature."),
        )
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature()
                .with_counter(named("slime"))
                .not_subtype("Horror"),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                set_base_pt: Some((2, 2)),
                ..Default::default()
            },
        }))
}
