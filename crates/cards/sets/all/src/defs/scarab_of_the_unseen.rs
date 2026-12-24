use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::SCARAB_OF_THE_UNSEEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Scarab of the Unseen: {T}, Sacrifice this artifact: Return all Auras attached to target permanent you own to their owners' hands. Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCARAB_OF_THE_UNSEEN,"Scarab of the Unseen","{2}")
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::permanent().you_own())], then_draw_next_upkeep(Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().subtype("Aura").attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))))))).with_text("{T}, Sacrifice this artifact: Return all Auras attached to target permanent you own to their owners' hands. Draw a card at the beginning of the next turn's upkeep."))
}
