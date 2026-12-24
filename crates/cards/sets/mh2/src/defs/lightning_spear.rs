use crate::helpers::*;
use crate::ids::LIGHTNING_SPEAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightning Spear: Equipped creature gets +1/+0 and has trample.
// {2}{R}, Sacrifice this Equipment: It deals 3 damage to any target.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIGHTNING_SPEAR, "Lightning Spear", "{1}{R}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{2}{R}, Sacrifice this Equipment: It deals 3 damage to any target."),
        )
        .with_ability(Ability::equip("{1}"))
}
