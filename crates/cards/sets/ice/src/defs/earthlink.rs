use crate::helpers::ice_age::upkeep_or_sacrifice;
use crate::helpers::*;
use crate::ids::EARTHLINK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Earthlink: At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}.
// Whenever a creature dies, that creature's controller sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EARTHLINK,"Earthlink","{3}{B}{R}{G}")
.with_ability(upkeep_or_sacrifice("{2}").with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}."))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature()), vec![], Effect::PlayerSacrifices { player: PlayerRef::ControllerOf(That::Triggering), filter: ObjectFilter::permanent().with_type(CardType::Land), count: Amount::Fixed(1) }).with_text("Whenever a creature dies, that creature's controller sacrifices a land of their choice."))
}
