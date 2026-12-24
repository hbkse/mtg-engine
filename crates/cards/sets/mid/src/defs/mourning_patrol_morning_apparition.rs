use crate::helpers::*;
use crate::ids::MOURNING_PATROL_MORNING_APPARITION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Mourning Patrol: Vigilance
// Disturb {3}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Morning Apparition: Flying, vigilance
// If Morning Apparition would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOURNING_PATROL_MORNING_APPARITION,
        "Mourning Patrol",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::disturb("{3}{W}"))
    .with_back_face(
        CardDefinition::creature(
            MOURNING_PATROL_MORNING_APPARITION,
            "Morning Apparition",
            "",
            &["Spirit", "Soldier"],
            2,
            1,
        )
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(exile_instead_of_graveyard()),
    )
}
