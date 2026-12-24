use crate::ids::WAYWARD_GUIDE_BEAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wayward Guide-Beast: Trample, haste
// Whenever this creature deals combat damage to a player, return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYWARD_GUIDE_BEAST,
        "Wayward Guide-Beast",
        "{R}",
        &["Beast"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, return a land you control to its owner's hand."),
    )
}
