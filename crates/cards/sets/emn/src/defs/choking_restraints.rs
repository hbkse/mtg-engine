use crate::helpers::*;
use crate::ids::CHOKING_RESTRAINTS;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Choking Restraints: Enchant creature
// Enchanted creature can't attack or block.
// {3}{W}{W}, Sacrifice this Aura: Exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHOKING_RESTRAINTS,
        "Choking Restraints",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        // The sacrificed Aura's last known attachment (rule 608.2h).
        Ability::activated(
            vec![mana("{3}{W}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::exile(Objects::Attached),
        )
        .with_text("{3}{W}{W}, Sacrifice this Aura: Exile enchanted creature."),
    )
}
