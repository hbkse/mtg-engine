use crate::ids::TREEFOLK_MYSTIC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Treefolk Mystic: Whenever this creature blocks or becomes blocked by a creature, destroy all Auras attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TREEFOLK_MYSTIC, "Treefolk Mystic", "{3}{G}", &["Treefolk"], 2, 4)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: true, blocked: Some(ObjectFilter::creature()) }, Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: Some(ObjectFilter::creature()) }]), vec![], Effect::Destroy(Objects::Matching(ObjectFilter::permanent().subtype("Aura").attached_to(ObjectFilter::permanent().among(Objects::Triggering))))).with_text("Whenever this creature blocks or becomes blocked by a creature, destroy all Auras attached to that creature."))
}
