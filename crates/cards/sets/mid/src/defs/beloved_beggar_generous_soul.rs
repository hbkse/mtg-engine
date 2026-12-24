use crate::ids::BELOVED_BEGGAR_GENEROUS_SOUL;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Beloved Beggar: Disturb {4}{W}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Generous Soul: Flying, vigilance
// If Generous Soul would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELOVED_BEGGAR_GENEROUS_SOUL,
        "Beloved Beggar",
        "{1}{W}",
        &["Human", "Peasant"],
        0,
        4,
    )
    .with_ability(Ability::disturb("{4}{W}{W}"))
    .with_back_face(
        CardDefinition::creature(
            BELOVED_BEGGAR_GENEROUS_SOUL,
            "Generous Soul",
            "",
            &["Spirit"],
            4,
            4,
        )
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Flying, Vigilance])
        // Rule 614.1a: from anywhere, the stack included.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::Exile,
        })),
    )
}
