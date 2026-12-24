use crate::helpers::*;
use crate::ids::FELOTHAR_THE_STEADFAST;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Felothar the Steadfast: Each creature you control assigns combat damage equal to its toughness rather than its power.
// Creatures you control can attack as though they didn't have defender.
// {3}, {T}, Sacrifice another creature: Draw cards equal to the sacrificed creature's toughness, then discard cards equal to its power.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the sacrificed creature as it last existed.
    let its = |what| Amount::Quantity {
        of: Objects::PermanentsPaidForCost,
        what,
    };
    CardDefinition::creature(FELOTHAR_THE_STEADFAST, "Felothar the Steadfast", "{1}{W}{B}{G}", &["Human", "Warrior"], 0, 5)
        .legendary()
        .with_ability(Ability::Static(
            StaticAbility::AssignCombatDamageByToughness {
                filter: creatures_you_control(),
            },
        ))
        .with_ability(Ability::Static(StaticAbility::AttackAsThoughNoDefender {
            filter: creatures_you_control(),
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: its(Quantity::Toughness),
                    },
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(its(Quantity::Power)),
                    },
                ]),
            )
            .with_text("{3}, {T}, Sacrifice another creature: Draw cards equal to the sacrificed creature's toughness, then discard cards equal to its power."),
        )
}
