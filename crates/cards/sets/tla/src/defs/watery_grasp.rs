use crate::ids::WATERY_GRASP;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Watery Grasp: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// Waterbend {5}: Enchanted creature's owner shuffles it into their library. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WATERY_GRASP,
        "Watery Grasp",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{5}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Attached,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("Waterbend {5}: Enchanted creature's owner shuffles it into their library."),
    )
}
