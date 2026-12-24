use crate::ids::SUBLIME_EXHALATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sublime Exhalation: Undaunted (This spell costs {1} less to cast for each opponent.)
// Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUBLIME_EXHALATION, "Sublime Exhalation", "{6}{W}")
        .with_ability(Ability::undaunted())
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
}
