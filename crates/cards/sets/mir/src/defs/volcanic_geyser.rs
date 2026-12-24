use crate::ids::VOLCANIC_GEYSER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Volcanic Geyser: Volcanic Geyser deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLCANIC_GEYSER, "Volcanic Geyser", "{X}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::X,
        },
    )
}
