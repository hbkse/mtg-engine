use crate::helpers::may_draw_then_discard;
use crate::ids::STADIUM_TIDALMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Stadium Tidalmage: Whenever this creature enters or attacks, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STADIUM_TIDALMAGE, "Stadium Tidalmage", "{2}{U}{R}", &["Djinn", "Sorcerer"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this creature enters or attacks, you may draw a card. If you do, discard a card."),
    )
}
