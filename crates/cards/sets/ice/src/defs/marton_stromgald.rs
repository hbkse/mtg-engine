use crate::helpers::*;
use crate::ids::MARTON_STROMGALD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Márton Stromgald: Whenever Márton Stromgald attacks, other attacking creatures get +1/+1 until end of turn for each attacking creature other than Márton Stromgald.
// Whenever Márton Stromgald blocks, other blocking creatures get +1/+1 until end of turn for each blocking creature other than Márton Stromgald.
pub fn card() -> CardDefinition {
    let others = |fighting: ObjectFilter| Effect::Pump {
        what: Objects::Matching(fighting.clone().other()),
        power: count(fighting.clone().other()),
        toughness: count(fighting.other()),
    };
    CardDefinition::creature(MARTON_STROMGALD,"Márton Stromgald","{2}{R}{R}",&["Human","Knight"],1,1).legendary()
.with_ability(Ability::triggered(Trigger::this_attacks(), vec![], others(ObjectFilter::creature().attacking())).with_text("Whenever Márton Stromgald attacks, other attacking creatures get +1/+1 until end of turn for each attacking creature other than Márton Stromgald."))
.with_ability(Ability::triggered(Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }, vec![], others(ObjectFilter::creature().is_blocking())).with_text("Whenever Márton Stromgald blocks, other blocking creatures get +1/+1 until end of turn for each blocking creature other than Márton Stromgald."))
}
