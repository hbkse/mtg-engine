use crate::helpers::*;
use crate::ids::NINJAS_KUNAI;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ninja's Kunai: Equipped creature has "{1}, {T}, Sacrifice Ninja's Kunai: Ninja's Kunai deals 3 damage to any target."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NINJAS_KUNAI, "Ninja's Kunai", "{1}", "{1}").with_ability(
        // Rule 201.5a: "Ninja's Kunai" is the Equipment that granted it.
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().granting_source()),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::PaidForCost,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("{1}, {T}, Sacrifice Ninja's Kunai: Ninja's Kunai deals 3 damage to any target.")),
        }),
    )
}
