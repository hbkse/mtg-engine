use crate::ids::REFLECTIONS_OF_LITTJARA;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Reflections of Littjara: As this enchantment enters, choose a creature type.
// Whenever you cast a spell of the chosen type, copy that spell. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REFLECTIONS_OF_LITTJARA, "Reflections of Littjara", "{4}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().chosen_type()),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("Whenever you cast a spell of the chosen type, copy that spell."),
        )
}
