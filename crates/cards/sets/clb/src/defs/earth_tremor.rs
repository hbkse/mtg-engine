use crate::helpers::*;
use crate::ids::EARTH_TREMOR;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Earth Tremor: Earth Tremor deals damage to target creature or planeswalker equal to the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EARTH_TREMOR, "Earth Tremor", "{3}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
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
