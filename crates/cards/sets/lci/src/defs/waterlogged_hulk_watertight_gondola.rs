use crate::helpers::*;
use crate::ids::WATERLOGGED_HULK_WATERTIGHT_GONDOLA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Waterlogged Hulk: {T}: Mill a card. (Put the top card of your library into your graveyard.)
// Craft with Island {3}{U} ({3}{U}, Exile this artifact, Exile an Island you control or an Island card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Watertight Gondola: Vigilance
// Descend 8 — This Vehicle can't be blocked as long as there are eight or more permanent cards in your graveyard.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        WATERLOGGED_HULK_WATERTIGHT_GONDOLA,
        "Waterlogged Hulk",
        "{U}",
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Mill a card."),
    )
    .with_ability(craft_with_subtype("Island", "{3}{U}"))
    .with_back_face(
        CardDefinition::artifact(
            WATERLOGGED_HULK_WATERTIGHT_GONDOLA,
            "Watertight Gondola",
            "",
        )
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Vigilance])
        // Descend 8 (an ability word): permanent cards in your
        // graveyard now.
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 8,
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlocked,
            },
        ))
        .with_ability(Ability::crew(1)),
    )
}
