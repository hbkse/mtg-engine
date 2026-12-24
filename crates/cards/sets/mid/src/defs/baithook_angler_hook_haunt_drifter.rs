use crate::helpers::*;
use crate::ids::BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Baithook Angler: Disturb {1}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Hook-Haunt Drifter: Flying
// If Hook-Haunt Drifter would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER,
        "Baithook Angler",
        "{1}{U}",
        &["Human", "Peasant"],
        2,
        1,
    )
    .with_ability(Ability::disturb("{1}{U}"))
    .with_back_face(
        CardDefinition::creature(
            BAITHOOK_ANGLER_HOOK_HAUNT_DRIFTER,
            "Hook-Haunt Drifter",
            "",
            &["Spirit"],
            1,
            2,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(exile_instead_of_graveyard()),
    )
}
