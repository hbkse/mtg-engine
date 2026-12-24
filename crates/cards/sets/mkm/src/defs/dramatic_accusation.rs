use crate::helpers::mana;
use crate::ids::DRAMATIC_ACCUSATION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dramatic Accusation: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// {U}{U}: Shuffle enchanted creature into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAMATIC_ACCUSATION,
        "Dramatic Accusation",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, tap enchanted creature."),
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Attached,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("{U}{U}: Shuffle enchanted creature into its owner's library."),
    )
}
