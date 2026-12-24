use crate::ids::ORIMS_THUNDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orim's Thunder: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Destroy target artifact or enchantment. If this spell was kicked, it deals damage equal to that permanent's mana value to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORIMS_THUNDER, "Orim's Thunder", "{2}{W}")
        .with_ability(Ability::kicker("{R}"))
        .spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Enchantment]),
                ),
                TargetSpec::creature().separate_word().if_kicked(),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(
                    Condition::Kicked,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(1),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        },
                    },
                ),
            ]),
        )
}
