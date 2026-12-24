use crate::ids::SPIRIT_WATER_REVIVAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spirit Water Revival: As an additional cost to cast this spell, you may waterbend {6}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Draw two cards. If this spell's additional cost was paid, instead shuffle your graveyard into your library, draw seven cards, and you have no maximum hand size for the rest of the game.
// Exile Spirit Water Revival.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPIRIT_WATER_REVIVAL, "Spirit Water Revival", "{1}{U}{U}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::waterbend("{6}")))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::If {
                    condition: Condition::AdditionalCostPaid,
                    then: Box::new(Effect::seq(vec![
                        Effect::PutIntoLibrary {
                            what: Objects::Matching(
                                ObjectFilter::card_in_graveyard().you_control(),
                            ),
                            position: mtg_engine_core::effect::LibraryPosition::Shuffled,
                        },
                        Effect::draw(7),
                        Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
                    ])),
                    otherwise: Some(Box::new(Effect::draw(2))),
                },
                Effect::exile(Objects::This),
            ]),
        )
}
