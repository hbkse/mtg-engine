use crate::ids::DEAD_IRON_SLEDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Dead-Iron Sledge: Whenever equipped creature blocks or becomes blocked by a creature, destroy both creatures.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEAD_IRON_SLEDGE, "Dead-Iron Sledge", "{1}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::triggered(Trigger::AnyOf(vec![
    Trigger::Blocks { what: ObjectFilter::attached(), each_creature: true, blocked: None },
    Trigger::BecomesBlocked { what: ObjectFilter::attached(), each_creature: true, by: None },
]), vec![], Effect::Destroy(Objects::Matching(ObjectFilter::creature().any_of(vec![ObjectFilter::creature().among(Objects::Triggering), ObjectFilter::creature().among(Objects::TriggeringOther)])))).with_text("Whenever equipped creature blocks or becomes blocked by a creature, destroy both creatures."))
}
