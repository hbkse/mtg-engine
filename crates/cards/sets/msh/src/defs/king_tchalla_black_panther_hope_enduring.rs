use crate::helpers::*;
use crate::ids::KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// King T'Challa: Flash
// Whenever a player draws their second card each turn, you draw a card.
// {4}{W}{U}: Transform King T'Challa. Activate only as a sorcery.
// // Black Panther, Hope Enduring: Flash
// Double strike
// Prevent all damage that would be dealt to Black Panther.
// Whenever Black Panther deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING,
        "King T'Challa",
        "{1}{W}{U}",
        &["Human", "Noble", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(Trigger::draws(Who::Any, Some(2)), vec![], Effect::draw(1))
            .with_text("Whenever a player draws their second card each turn, you draw a card."),
    )
    .with_ability(transform_ability(
        "{4}{W}{U}",
        "{4}{W}{U}: Transform King T'Challa. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            KING_TCHALLA_BLACK_PANTHER_HOPE_ENDURING,
            "Black Panther, Hope Enduring",
            "{4}{W}{U}",
            &["Human", "Warrior", "Hero"],
            3,
            3,
        )
        .legendary()
        .with_keywords(&[Flash, DoubleStrike])
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
        }))
        .with_ability(combat_damage_draw(
            "Whenever Black Panther deals combat damage to a player, draw a card.",
        )),
    )
}

/// "Whenever [this] deals combat damage to a player, draw a card."
fn combat_damage_draw(text: &str) -> Ability {
    Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::draw(1),
    )
    .with_text(text)
}
