use crate::helpers::*;
use crate::ids::ROAR_OF_THE_CROWD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Roar of the Crowd: Choose a creature type. Roar of the Crowd deals damage to any target equal to the number of permanents you control of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROAR_OF_THE_CROWD, "Roar of the Crowd", "{3}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            // Rule 608.2d: chosen as it resolves, after the target.
            Effect::ChooseCreatureType,
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().chosen_type().you_control()),
            },
        ]),
    )
}
