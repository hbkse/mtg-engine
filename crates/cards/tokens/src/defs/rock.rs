use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A Rock token: "a colorless Equipment artifact token named Rock with
/// \"Equipped creature has '{1}, {T}, Sacrifice Rock: This creature deals 2
/// damage to any target'\" and equip {1}".
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Rock", &["Equipment"])
        // Rule 201.5a: "Rock" is the Equipment that granted it; the creature
        // is the source of the ability and of the damage.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![
                        crate::helpers::mana("{1}"),
                        Cost::Tap,
                        Cost::SacrificeMatching(ObjectFilter::permanent().granting_source()),
                    ],
                    vec![TargetSpec::any_target()],
                    Effect::damage(2, 0),
                )
                .with_text("{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target."),
            ),
        }))
        .with_ability(Ability::equip("{1}"))
}
