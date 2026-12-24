use crate::ids::ROLLING_THUNDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rolling Thunder: Rolling Thunder deals X damage divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROLLING_THUNDER, "Rolling Thunder", "{X}{R}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided_x()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
