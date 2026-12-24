use crate::helpers::*;
use crate::ids::TEZZERET_BETRAYER_OF_FLESH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, CharacteristicChanges, Condition, Effect, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tezzeret, Betrayer of Flesh: The first activated ability of an artifact you activate each turn costs {2} less to activate.
// +1: Draw two cards. Then discard two cards unless you discard an artifact card.
// −2: Target artifact becomes an artifact creature. If it isn't a Vehicle, it has base power and toughness 4/4.
// −6: You get an emblem with "Whenever an artifact you control becomes tapped, draw a card."
pub fn card() -> CardDefinition {
    let your_artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::planeswalker(
        TEZZERET_BETRAYER_OF_FLESH,
        "Tezzeret, Betrayer of Flesh",
        "{2}{U}{U}",
        "Tezzeret",
        4,
    )
    .legendary()
    // Rules 602.2b / 118.7a: the first activation each turn (mana abilities
    // included) of an artifact you control; the cost is determined before
    // this activation is recorded.
    .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
        your_artifacts(),
        Amount::IfElse {
            condition: Box::new(Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::IncludingManaAbilities)
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    )),
                window: Window::ThisTurn,
            }))),
            then: Box::new(Amount::Fixed(2)),
            otherwise: Box::new(Amount::Fixed(0)),
        },
    )))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("taken"),
                        n: 0,
                    },
                    discard(2),
                ),
            ]),
        )
        .with_text("+1: Draw two cards. Then discard two cards unless you discard an artifact card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        // Rule 205.1b: "becomes an artifact creature"
                        // keeps its other types and subtypes.
                        add_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().not_subtype("Vehicle"),
                    },
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_base_pt: Some((4, 4)),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ),
            ]),
        )
        .with_text("−2: Target artifact becomes an artifact creature. If it isn't a Vehicle, it has base power and toughness 4/4."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::becomes_tapped(your_artifacts()),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever an artifact you control becomes tapped, draw a card.")],
            },
        )
        .with_text("−6: You get an emblem with \"Whenever an artifact you control becomes tapped, draw a card.\""),
    )
}
