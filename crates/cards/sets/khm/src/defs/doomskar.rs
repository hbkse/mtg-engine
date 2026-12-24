use crate::ids::DOOMSKAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Doomskar: Destroy all creatures.
// Foretell {1}{W}{W}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOOMSKAR, "Doomskar", "{3}{W}{W}")
        .with_ability(Ability::foretell("{1}{W}{W}"))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
}
