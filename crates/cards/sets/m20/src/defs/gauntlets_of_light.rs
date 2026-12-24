use crate::helpers::*;
use crate::ids::GAUNTLETS_OF_LIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gauntlets of Light: Enchant creature
// Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its power.
// Enchanted creature has "{2}{W}: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GAUNTLETS_OF_LIGHT,
        "Gauntlets of Light",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: ObjectFilter::attached(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{2}{W}")], vec![], Effect::Untap(Objects::This))
                .with_text("{2}{W}: Untap this creature."),
        ),
    }))
}
