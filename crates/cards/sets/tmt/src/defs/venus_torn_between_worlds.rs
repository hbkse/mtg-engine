use crate::helpers::*;
use crate::ids::VENUS_TORN_BETWEEN_WORLDS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Venus, Torn Between Worlds: Whenever Venus is dealt damage, put that many +1/+1 counters on her. (She must survive the damage to get the counters.)
// Whenever a creature you control with a counter on it deals combat damage to a player, you may pay {U}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENUS_TORN_BETWEEN_WORLDS,
        "Venus, Torn Between Worlds",
        "{4}{G}",
        &["Mutant", "Frog", "Turtle"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever Venus is dealt damage, put that many +1/+1 counters on her."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_any_counter(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control with a counter on it deals combat damage to a player, you may pay {U}. If you do, draw a card."),
    )
}
