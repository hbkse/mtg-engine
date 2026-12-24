use crate::helpers::mana;
use crate::ids::SHATTERED_EGO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shattered Ego: Enchant creature
// Enchanted creature gets -3/-0.
// {3}{U}{U}: Put enchanted creature into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHATTERED_EGO,
        "Shattered Ego",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{U}")],
            vec![],
            // Rule 401.7: on the bottom of a library with two or fewer cards.
            Effect::PutIntoLibrary {
                what: Objects::Attached,
                position: LibraryPosition::NthFromTop(3),
            },
        )
        .with_text(
            "{3}{U}{U}: Put enchanted creature into its owner's library third from the top.",
        ),
    )
}
