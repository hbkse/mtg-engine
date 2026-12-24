use crate::ids::TERMINUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Terminus: Put all creatures on the bottom of their owners' libraries.
// Miracle {W} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TERMINUS, "Terminus", "{4}{W}{W}")
        .with_ability(Ability::miracle("{W}"))
        .spell(
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::creature()),
                position: LibraryPosition::BottomArrangedByOwner,
            },
        )
}
