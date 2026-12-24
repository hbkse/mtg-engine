use crate::helpers::*;
use crate::ids::OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Overwhelmed Archivist: When this creature enters, draw a card, then discard a card.
// Disturb {3}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Archive Haunt: Flying
// Whenever this creature attacks, draw a card, then discard a card.
// If Archive Haunt would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT,
        "Overwhelmed Archivist",
        "{2}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
    .with_ability(Ability::disturb("{3}{U}"))
    .with_back_face(
        CardDefinition::creature(
            OVERWHELMED_ARCHIVIST_ARCHIVE_HAUNT,
            "Archive Haunt",
            "",
            &["Spirit", "Wizard"],
            2,
            1,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_attacks(loot())
                .with_text("Whenever this creature attacks, draw a card, then discard a card."),
        )
        .with_ability(exile_instead_of_graveyard()),
    )
}
