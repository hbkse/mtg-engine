use crate::helpers::*;
use crate::ids::KAITO_CUNNING_INFILTRATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaito, Cunning Infiltrator: Whenever a creature you control deals combat damage to a player, put a loyalty counter on Kaito. +1: Up to one target creature you control can't be blocked this turn. Draw a card, then discard a card. −2: Create a 2/1 blue Ninja creature token. −9: You get an emblem with "Whenever a player casts a spell, you create a 2/1 blue Ninja creature token."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAITO_CUNNING_INFILTRATOR,
        "Kaito, Cunning Infiltrator",
        "{1}{U}{U}",
        "Kaito",
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control deals combat damage to a player, put a loyalty counter on Kaito."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().you_control().optional()],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                Effect::draw(1),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                },
            ]),
        )
        .with_text("+1: Up to one target creature you control can't be blocked this turn. Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("fdn", token_ids::NINJA_2_1_BLUE), 1),
        )
        .with_text("−2: Create a 2/1 blue Ninja creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::CreateEmblem {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::casts(Who::Any, ObjectFilter::spell()),
                    vec![],
                    Effect::create_tokens(token("fdn", token_ids::NINJA_2_1_BLUE), 1),
                )],
            },
        )
        .with_text("−9: You get an emblem with \"Whenever a player casts a spell, you create a 2/1 blue Ninja creature token.\""),
    )
}
