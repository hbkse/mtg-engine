use crate::helpers::*;
use crate::ids::COORDINATED_BARRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coordinated Barrage: Choose a creature type. Coordinated Barrage deals damage to target attacking or blocking creature equal to the number of permanents you control of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COORDINATED_BARRAGE, "Coordinated Barrage", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![
            // Chosen as it resolves.
            Effect::ChooseCreatureType,
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().chosen_type().you_control()),
            },
        ]),
    )
}
