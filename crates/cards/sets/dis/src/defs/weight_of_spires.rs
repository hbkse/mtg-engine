use crate::helpers::*;
use crate::ids::WEIGHT_OF_SPIRES;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Weight of Spires: Weight of Spires deals damage to target creature equal to the number of nonbasic lands that creature's controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WEIGHT_OF_SPIRES, "Weight of Spires", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .controlled_by_target_or_its_controller(0),
            ),
        },
    )
}
