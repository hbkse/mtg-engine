use crate::helpers::ice_age::snow;
use crate::helpers::*;
use crate::ids::VISCERID_DRONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Viscerid Drone: {T}, Sacrifice a creature and a Swamp: Destroy target nonartifact creature. It can't be regenerated.
// {T}, Sacrifice a creature and a snow Swamp: Destroy target creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    let costs = |swamp: ObjectFilter| {
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(creatures_you_control()),
            Cost::SacrificeMatching(swamp.you_control()),
        ]
    };
    CardDefinition::creature(VISCERID_DRONE,"Viscerid Drone","{1}{U}",&["Homarid","Drone"],1,2)
.with_ability(Ability::activated(costs(ObjectFilter::permanent().subtype("Swamp")), vec![TargetSpec::object(ObjectFilter::creature().not_type(CardType::Artifact))], Effect::destroy_no_regeneration(Objects::Target(0))).with_text("{T}, Sacrifice a creature and a Swamp: Destroy target nonartifact creature. It can't be regenerated."))
.with_ability(Ability::activated(costs(snow("Swamp")), vec![TargetSpec::creature()], Effect::destroy_no_regeneration(Objects::Target(0))).with_text("{T}, Sacrifice a creature and a snow Swamp: Destroy target creature. It can't be regenerated."))
}
