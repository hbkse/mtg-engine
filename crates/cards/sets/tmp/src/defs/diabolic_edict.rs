use crate::helpers::*;
use crate::ids::DIABOLIC_EDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Diabolic Edict: Target player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIABOLIC_EDICT, "Diabolic Edict", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        },
    )
}
