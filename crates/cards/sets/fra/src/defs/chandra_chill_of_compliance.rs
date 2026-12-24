use crate::helpers::*;
use crate::ids::CHANDRA_CHILL_OF_COMPLIANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Chill of Compliance: +1: Surveil 1. If you put a noncreature, nonland card into your graveyard this way, put that card into your hand. +1: Add {U}. Spend this mana only to cast a noncreature spell. −X: Tap target artifact or creature. Put X stun counters on it. −6: You get an emblem with "Whenever you cast a spell, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_CHILL_OF_COMPLIANCE,
        "Chandra, Chill of Compliance",
        "{1}{U}{U}",
        "Chandra",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::surveil(1).named("surveiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("surveiled"),
                        filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                    },
                    Effect::ReturnToHand(Objects::named("surveiled")),
                ),
            ]),
        )
        .with_text("+1: Surveil 1. If you put a noncreature, nonland card into your graveyard this way, put that card into your hand."),
    )
    .with_ability(
        // Rule 605.1a: a loyalty ability is never a mana ability; it uses
        // the stack.
        Ability::loyalty(
            1,
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                restriction: Some(ManaRestriction {
                    other_costs: false,
                    equip_abilities: false,
                    spells: Some(ObjectFilter::spell().not_type(CardType::Creature)),
                    abilities_of: None,
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
        .with_text("+1: Add {U}. Spend this mana only to cast a noncreature spell."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: stun(),
                    count: Amount::X,
                },
            ]),
        )
        .with_text("−X: Tap target artifact or creature. Put X stun counters on it."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::you_cast(ObjectFilter::spell()),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever you cast a spell, draw a card.")],
            },
        )
        .with_text("−6: You get an emblem with \"Whenever you cast a spell, draw a card.\""),
    )
}
