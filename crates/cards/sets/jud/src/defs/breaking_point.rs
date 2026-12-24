use crate::helpers::*;
use crate::ids::BREAKING_POINT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Breaking Point: Any player may have Breaking Point deal 6 damage to them. If no one does, destroy all creatures. Creatures destroyed this way can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BREAKING_POINT, "Breaking Point", "{1}{R}{R}").spell(
        vec![],
        unless_any_player_damaged(
            6,
            Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
        ),
    )
}
