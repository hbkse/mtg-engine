use crate::helpers::ice_age::snow_land;
use crate::ids::AVALANCHE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Avalanche: Destroy X target snow lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AVALANCHE, "Avalanche", "{X}{2}{R}{R}").spell(
        vec![TargetSpec::object(snow_land()).exactly(Amount::X)],
        Effect::Destroy(Objects::EachTarget),
    )
}
