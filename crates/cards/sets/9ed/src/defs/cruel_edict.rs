use crate::ids::CRUEL_EDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruel Edict: Target opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUEL_EDICT, "Cruel Edict", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        },
    )
}
