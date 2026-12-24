use crate::ids::OGRE_LEADFOOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Ogre Leadfoot: Whenever this creature becomes blocked by an artifact creature, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OGRE_LEADFOOT, "Ogre Leadfoot", "{4}{R}", &["Ogre"], 3, 3)
.with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: Some(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact]))) }, vec![], Effect::Destroy(Objects::Triggering)).with_text("Whenever this creature becomes blocked by an artifact creature, destroy that creature."))
}
