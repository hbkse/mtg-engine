use crate::ids::KAITO_BANE_OF_NIGHTMARES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaito, Bane of Nightmares: Ninjutsu {1}{U}{B} ({1}{U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// During your turn, as long as Kaito has one or more loyalty counters on him, he's a 3/4 Ninja creature and has hexproof.
// +1: You get an emblem with "Ninjas you control get +1/+1."
// 0: Surveil 2. Then draw a card for each opponent who lost life this turn.
// −2: Tap target creature. Put two stun counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAITO_BANE_OF_NIGHTMARES,
        "Kaito, Bane of Nightmares",
        "{2}{U}{B}",
        "Kaito",
        4,
    )
    .legendary()
    // Rule 702.49a; entering this way, he gets his loyalty (306.5b).
    .with_ability(Ability::ninjutsu("{1}{U}{B}"))
    // Rule 205.1a: a creature, and no longer a planeswalker while he is.
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::YourTurn,
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_counter(CounterKind::Loyalty),
            },
        ]),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_types: Some(vec![CardType::Creature]),
                set_subtypes: Some(vec!["Ninja".into()]),
                add_abilities: vec![Ability::Keyword(Keyword::Hexproof)],
                set_base_pt: Some((3, 4)),
                ..Default::default()
            },
        },
    ))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::anthem(
                    ObjectFilter::permanent().subtype("Ninja").you_control(),
                    1,
                    1,
                )],
            },
        )
        .with_text("+1: You get an emblem with \"Ninjas you control get +1/+1.\""),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::Surveil(Amount::Fixed(2)),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::happened_this_turn(
                            EventFilter::new(EventKind::LifeLost)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        )),
                    },
                },
            ]),
        )
        .with_text("0: Surveil 2. Then draw a card for each opponent who lost life this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::Named("stun".into()),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("−2: Tap target creature. Put two stun counters on it."),
    )
}
