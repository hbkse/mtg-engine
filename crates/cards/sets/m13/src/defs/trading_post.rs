use crate::helpers::*;
use crate::ids::TRADING_POST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trading Post: {1}, {T}, Discard a card: You gain 4 life.
// {1}, {T}, Pay 1 life: Create a 0/1 white Goat creature token.
// {1}, {T}, Sacrifice a creature: Return target artifact card from your graveyard to your hand.
// {1}, {T}, Sacrifice an artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRADING_POST, "Trading Post", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::gain_life(4),
            )
            .with_text("{1}, {T}, Discard a card: You gain 4 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::create_tokens(token("m13", token_ids::GOAT), 1),
            )
            .with_text("{1}, {T}, Pay 1 life: Create a 0/1 white Goat creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(Artifact)
                        .you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}, {T}, Sacrifice a creature: Return target artifact card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().with_type(Artifact).you_control(),
                    ),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Sacrifice an artifact: Draw a card."),
        )
}
