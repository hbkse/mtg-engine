use crate::helpers::*;
use crate::ids::SOARING_HOPE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soaring Hope: Enchant creature
// When this Aura enters, you gain 3 life.
// Enchanted creature has flying.
// {W}: Put this Aura on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SOARING_HOPE,
        "Soaring Hope",
        "{4}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this Aura enters, you gain 3 life."),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Top,
            },
        )
        .with_text("{W}: Put this Aura on top of its owner's library."),
    )
}
