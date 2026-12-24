use crate::helpers::*;
use crate::ids::AJANI_UNRELENTING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ajani Unrelenting: Whenever you activate a loyalty ability, create a 2/2 colorless Wizard Soldier creature token named Cadet. +1: Creatures you control get +1/+0 and gain haste until end of turn. −2: Discard your hand, then draw a card for each creature you control. −3: Ajani deals 4 damage to each creature except for tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_UNRELENTING,
        "Ajani Unrelenting",
        "{4}{R}{R}",
        "Ajani",
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::activates_ability(Who::You, true),
            vec![],
            Effect::create_tokens(token("fra", token_ids::CADET), 1),
        )
        .with_text("Whenever you activate a loyalty ability, create a 2/2 colorless Wizard Soldier creature token named Cadet."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                pump_all(creatures_you_control(), Amount::Fixed(1)),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
            ]),
        )
        .with_text("+1: Creatures you control get +1/+0 and gain haste until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(creatures_you_control()),
                },
            ]),
        )
        .with_text("−2: Discard your hand, then draw a card for each creature you control."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().any_of(vec![
                    ObjectFilter::creature().token(false),
                    ObjectFilter::creature().opponent_controls(),
                ])),
                amount: Amount::Fixed(4),
            },
        )
        .with_text("−3: Ajani deals 4 damage to each creature except for tokens you control."),
    )
}
