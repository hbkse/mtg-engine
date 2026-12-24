use crate::ids::INFERNAL_HARVEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Infernal Harvest: As an additional cost to cast this spell, return X Swamps you control to their owner's hand.
// Infernal Harvest deals X damage divided as you choose among any number of target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFERNAL_HARVEST, "Infernal Harvest", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ReturnX(
            ObjectFilter::permanent().subtype("Swamp"),
        )))
        .spell(
            vec![TargetSpec::creature().divided_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
