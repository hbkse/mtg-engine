use crate::helpers::ice_age::unless_pays;
use crate::helpers::*;
use crate::ids::MYSTIC_REMORA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Mystic Remora: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Whenever an opponent casts a noncreature spell, you may draw a card unless that player pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYSTIC_REMORA,"Mystic Remora","{U}")
.with_ability(Ability::cumulative_upkeep("{1}"))
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, noncreature_spell()), vec![], unless_pays(PlayerRef::Triggering, "{4}", Effect::Optional { effect: Box::new(Effect::draw(1)) })).with_text("Whenever an opponent casts a noncreature spell, you may draw a card unless that player pays {4}."))
}
