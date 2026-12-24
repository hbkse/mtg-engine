use crate::ids::DREAD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dread: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever a creature deals damage to you, destroy it.
// When Dread is put into a graveyard from anywhere, shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAD,
        "Dread",
        "{3}{B}{B}{B}",
        &["Elemental", "Incarnation"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever a creature deals damage to you, destroy it."),
    )
    .with_ability(
        // Rule 113.6k: it triggers on the card in the graveyard, from
        // whatever zone it came.
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("When Dread is put into a graveyard from anywhere, shuffle it into its owner's library."),
    )
}
