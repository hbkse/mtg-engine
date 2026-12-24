use crate::helpers::*;
use crate::ids::MORTARPOD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mortarpod: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +0/+1 and has "Sacrifice this creature: This creature deals 1 damage to any target."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MORTARPOD, "Mortarpod", "{2}", "{2}")
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::SacrificeThis],
                    vec![TargetSpec::any_target()],
                    // Rule 608.2h: the sacrificed creature is the source, as
                    // it last existed.
                    Effect::damage(1, 0),
                )
                .with_text("Sacrifice this creature: This creature deals 1 damage to any target."),
            ),
        }))
}
