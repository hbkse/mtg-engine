use crate::helpers::*;
use crate::ids::GAEAS_COURSER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Gaea's Courser: Whenever this creature attacks, if there are three or more creature cards in your graveyard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAEAS_COURSER,
        "Gaea's Courser",
        "{4}{G}",
        &["Centaur", "Soldier"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 3,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature attacks, if there are three or more creature cards in your graveyard, draw a card."),
    )
}
