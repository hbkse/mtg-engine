use crate::helpers::*;
use crate::ids::LILIANA_WAKER_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Liliana, Waker of the Dead: +1: Each player discards a card. Each opponent who can't loses 3 life.
// −3: Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard.
// −7: You get an emblem with "At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste."
pub fn card() -> CardDefinition {
    let graveyard = || count(ObjectFilter::card_in_graveyard().you_own());
    CardDefinition::planeswalker(
        LILIANA_WAKER_OF_THE_DEAD,
        "Liliana, Waker of the Dead",
        "{2}{B}{B}",
        "Liliana",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                // Rule 701.9a: a player with no cards in hand can't discard.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::card_in_hand().controlled_by_that_player(),
                            ),
                            n: 1,
                        })),
                        lose(3, PlayerRef::ThatPlayer),
                    )),
                },
                discard_for(1, PlayerRef::EachPlayer),
            ]),
        )
        .with_text("+1: Each player discards a card. Each opponent who can't loses 3 life."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(graveyard()), -1),
                toughness: Amount::Scaled(Box::new(graveyard()), -1),
            },
        )
        .with_text("−3: Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().with_type(Creature),
                    )],
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }.named("entered"),
                        // Rule 611.2a: no duration stated, so it lasts.
                        Effect::Continuous {
                            what: Objects::named("entered"),
                            kind: ContinuousEffectKind::GainAbility(Box::new(
                                Ability::Keyword(Haste),
                            )),
                            until_end_of_turn: false,
                        },
                    ]),
                )
                .with_text("At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste.")],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste.\""),
    )
}
