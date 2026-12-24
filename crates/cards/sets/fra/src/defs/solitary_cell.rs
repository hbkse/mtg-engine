use crate::helpers::*;
use crate::ids::SOLITARY_CELL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Solitary Cell: When this artifact enters, exile target nonland permanent an opponent controls with mana value 3 or less until this artifact leaves the battlefield. {1}, {T}, Discard a legendary card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOLITARY_CELL, "Solitary Cell", "{R}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .opponent_controls()
                        .max_mana_value(3),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this artifact enters, exile target nonland permanent an opponent controls with mana value 3 or less until this artifact leaves the battlefield."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::DiscardMatching(
                        ObjectFilter::card_in_hand().supertype(mtg_engine_core::card::Supertype::Legendary),
                    ),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Discard a legendary card: Draw a card."),
        )
}
