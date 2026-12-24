use crate::helpers::*;
use crate::ids::SWORD_OF_THE_AGES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sword of the Ages: This artifact enters tapped.
// {T}, Sacrifice this artifact and any number of creatures you control: This artifact deals X damage to any target, where X is the total power of the creatures sacrificed this way, then exile this artifact and those creature cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SWORD_OF_THE_AGES, "Sword of the Ages", "{6}")
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::attached_self(),
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeThis,
                    Cost::sacrifice_any_number(creatures_you_control(), 0),
                ],
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Aggregate {
                            over: Objects::PermanentsPaidForCost,
                            what: Aggregate::TotalPowerAsLastExisted,
                        },
                    },
                    Effect::exile(Objects::This),
                    Effect::exile(Objects::PermanentsPaidForCost),
                ]),
            )
            .with_text("{T}, Sacrifice this artifact and any number of creatures you control: This artifact deals X damage to any target, where X is the total power of the creatures sacrificed this way, then exile this artifact and those creature cards."),
        )
}
