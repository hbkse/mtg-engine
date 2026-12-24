use crate::helpers::*;
use crate::ids::MORTALITY_SPEAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mortality Spear: This spell costs {2} less to cast if you gained life this turn.
// Destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MORTALITY_SPEAR, "Mortality Spear", "{2}{B}{G}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(gained_life_this_turn()),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
}
