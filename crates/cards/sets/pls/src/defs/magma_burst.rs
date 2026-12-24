use crate::ids::MAGMA_BURST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magma Burst: Kicker—Sacrifice two lands. (You may sacrifice two lands in addition to any other costs as you cast this spell.)
// Magma Burst deals 3 damage to any target. If this spell was kicked, it deals 3 damage to another target.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 601.2h: two costs, two different lands.
    let land = || {
        Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::instant(MAGMA_BURST, "Magma Burst", "{3}{R}")
        .with_ability(Ability::kicker_with(vec![land(), land()]))
        .spell(
            vec![
                TargetSpec::any_target(),
                TargetSpec::any_target().if_kicked(),
            ],
            Effect::seq(vec![
                Effect::damage(3, 0),
                Effect::when(
                    Condition::Kicked,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(1),
                        amount: Amount::Fixed(3),
                    },
                ),
            ]),
        )
}
