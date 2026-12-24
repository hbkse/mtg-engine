use crate::helpers::*;
use crate::ids::GROUND_ASSAULT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ground Assault: Ground Assault deals damage to target creature equal to the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GROUND_ASSAULT, "Ground Assault", "{R}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
        },
    )
}
