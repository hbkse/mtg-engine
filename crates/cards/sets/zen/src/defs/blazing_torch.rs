use crate::ids::BLAZING_TORCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blazing Torch: Equipped creature can't be blocked by Vampires or Zombies.
// Equipped creature has "{T}, Sacrifice Blazing Torch: Blazing Torch deals 2 damage to any target."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLAZING_TORCH, "Blazing Torch", "{1}", "{1}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::permanent()
                    .subtype("Vampire")
                    .subtype("Zombie"),
            ),
        }))
        // Ruling: the Torch is the damage source, and it is sacrificed.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![
                        Cost::Tap,
                        Cost::SacrificeMatching(
                            ObjectFilter::permanent()
                                .with(Predicate::Source(SourceRelation::Granter)),
                        ),
                    ],
                    vec![TargetSpec::any_target()],
                    Effect::DealDamage {
                        from: Objects::PaidForCost,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(2),
                    },
                )
                .with_text(
                    "{T}, Sacrifice Blazing Torch: Blazing Torch deals 2 damage to any target.",
                ),
            ),
        }))
}
