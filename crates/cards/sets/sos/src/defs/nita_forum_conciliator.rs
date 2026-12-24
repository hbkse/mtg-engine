use crate::helpers::*;
use crate::ids::NITA_FORUM_CONCILIATOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Nita, Forum Conciliator: Whenever you cast a spell you don't own, put a +1/+1 counter on each creature you control.
// {2}, Sacrifice another creature: Exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NITA_FORUM_CONCILIATOR, "Nita, Forum Conciliator", "{1}{W}{B}", &["Human", "Advisor"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().with(Predicate::Not(Box::new(Predicate::Owner(
                        ControllerFilter::You,
                    )))),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you cast a spell you don't own, put a +1/+1 counter on each creature you control."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{2}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[Instant, Sorcery])
                        .opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            any_mana: true,
                            exiled_instead_of_graveyard: true,
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("{2}, Sacrifice another creature: Exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead. Activate only as a sorcery."),
        )
}
