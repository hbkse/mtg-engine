use crate::ids::ENHANCED_SURVEILLANCE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Enhanced Surveillance: You may look at an additional two cards each time you surveil.
// Exile this enchantment: Shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENHANCED_SURVEILLANCE, "Enhanced Surveillance", "{1}{U}")
        .with_ability(Ability::Static(StaticAbility::surveil_looks_at_additional(
            2,
        )))
        .with_ability(
            Ability::activated(
                vec![Cost::ExileThis],
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("Exile this enchantment: Shuffle your graveyard into your library."),
        )
}
