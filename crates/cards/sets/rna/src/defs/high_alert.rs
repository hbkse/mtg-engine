use crate::helpers::*;
use crate::ids::HIGH_ALERT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// High Alert: Each creature you control assigns combat damage equal to its toughness rather than its power.
// Creatures you control can attack as though they didn't have defender.
// {2}{W}{U}: Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIGH_ALERT, "High Alert", "{1}{W}{U}")
        .with_ability(Ability::Static(
            StaticAbility::AssignCombatDamageByToughness {
                filter: creatures_you_control(),
            },
        ))
        .with_ability(Ability::Static(StaticAbility::AttackAsThoughNoDefender {
            filter: creatures_you_control(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{U}")],
                vec![TargetSpec::creature()],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{2}{W}{U}: Untap target creature."),
        )
}
