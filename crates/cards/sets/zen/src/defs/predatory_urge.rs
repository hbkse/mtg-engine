use crate::ids::PREDATORY_URGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Predatory Urge: Enchant creature
// Enchanted creature has "{T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature."
pub fn card() -> CardDefinition {
    let power = |of| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::aura(PREDATORY_URGE, "Predatory Urge", "{3}{G}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: power(Objects::This),
                        },
                        Effect::DealDamage {
                            from: Objects::Target(0),
                            to: DamageTo::Each(ObjectFilter::attached_self()),
                            amount: power(Objects::Target(0)),
                        },
                    ]),
                )
                .with_text("{T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature."),
            ),
        }))
}
