use crate::helpers::*;
use crate::ids::DAMPING_ENGINE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Damping Engine: A player who controls more permanents than each other player can't play lands or cast artifact, creature, or enchantment spells. That player may sacrifice a permanent of their choice for that player to ignore this effect until end of turn.
pub fn card() -> CardDefinition {
    let mine = || Box::new(count(ObjectFilter::permanent().you_control()));
    let theirs = || Box::new(count(ObjectFilter::permanent().opponent_controls()));
    // Rule 109.5: each half is about one player, who may ignore it.
    let halves = [
        (
            Amount::Minus(mine(), theirs()),
            Who::You,
            PlayerRef::Controller,
        ),
        (
            Amount::Minus(theirs(), mine()),
            Who::Opponent,
            PlayerRef::EachOpponent,
        ),
    ];
    halves.into_iter().fold(
        CardDefinition::artifact(DAMPING_ENGINE, "Damping Engine", "{4}"),
        |card, (more, players, who)| {
            [
                StaticAbility::cant_play_lands(players),
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell().with(Predicate::Type(vec![
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                    ])),
                    casters: players,
                },
            ]
            .into_iter()
            .fold(card, |card, ability| {
                card.with_ability(Ability::as_long_as(
                    Condition::AmountAtLeast {
                        amount: more.clone(),
                        n: 1,
                    },
                    StaticAbility::MayIgnore {
                        ability: Box::new(ability),
                        who,
                        costs: vec![Cost::SacrificeMatching(
                            ObjectFilter::permanent().you_control(),
                        )],
                    },
                ))
            })
        },
    )
}
