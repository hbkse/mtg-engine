use crate::helpers::*;
use crate::ids::AMBITIOUS_FARMHAND_SEASONED_CATHAR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::Lifelink};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ambitious Farmhand: When this creature enters, you may search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// Coven — {1}{W}{W}: Transform this creature. Activate only if you control three or more creatures with different powers.
// // Seasoned Cathar: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBITIOUS_FARMHAND_SEASONED_CATHAR,
        "Ambitious Farmhand",
        "{1}{W}",
        &["Human", "Peasant"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .supertype(Supertype::Basic)
                    .subtype("Plains"),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic Plains card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(coven()),
            ..ActivatedAbility::new(
                vec![mana("{1}{W}{W}")],
                vec![],
                Effect::Transform(Objects::This),
            )
        })
        .with_text("Coven — {1}{W}{W}: Transform this creature. Activate only if you control three or more creatures with different powers."),
    )
    .with_back_face(
        CardDefinition::creature(
            AMBITIOUS_FARMHAND_SEASONED_CATHAR,
            "Seasoned Cathar",
            "",
            &["Human", "Knight"],
            3,
            3,
        )
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Lifelink]),
    )
}
