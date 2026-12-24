use crate::helpers::*;
use crate::ids::PESTILENT_CAULDRON_RESTORATIVE_BURST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pestilent Cauldron: {T}, Discard a card: Create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
// {1}, {T}: Each opponent mills cards equal to the amount of life you gained this turn.
// {4}, {T}: Exile four target cards from a single graveyard. Draw a card.
// // Restorative Burst: Return up to two target creature, land, and/or planeswalker cards from your graveyard to your hand. Each player gains 4 life. Exile Restorative Burst.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        PESTILENT_CAULDRON_RESTORATIVE_BURST,
        "Pestilent Cauldron",
        "{2}{B}",
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(
                token("stx", token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES),
                1,
            ),
        )
        .with_text("{T}, Discard a card: Create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::life_gained_this_turn(),
            },
        )
        .with_text("{1}, {T}: Each opponent mills cards equal to the amount of life you gained this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()),
                TargetSpec::object(ObjectFilter::card_in_graveyard()).same_zone_as(0),
                TargetSpec::object(ObjectFilter::card_in_graveyard()).same_zone_as(0),
                TargetSpec::object(ObjectFilter::card_in_graveyard()).same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget),
                Effect::draw(1),
            ]),
        )
        .with_text("{4}, {T}: Exile four target cards from a single graveyard. Draw a card."),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            PESTILENT_CAULDRON_RESTORATIVE_BURST,
            "Restorative Burst",
            "{3}{G}{G}",
        )
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature, CardType::Land, CardType::Planeswalker]),
            )
            .up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::EachTarget),
                Effect::GainLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::Fixed(4),
                },
                Effect::exile(Objects::This),
            ]),
        ),
    )
}
