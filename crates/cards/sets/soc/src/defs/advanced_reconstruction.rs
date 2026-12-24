use crate::helpers::*;
use crate::ids::ADVANCED_RECONSTRUCTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Advanced Reconstruction: (Gain the next level as a sorcery to add its ability.)
// At the beginning of your first main phase, mill a card, then exile a card from your graveyard at random. You may play the exiled card this turn.
// {1}{R}: Level 2
// Whenever one or more cards leave your graveyard, this Class deals 2 damage to each opponent.
// {1}{R}: Level 3
// Spells you cast from anywhere other than your hand cost {2} less to cast.
pub fn card() -> CardDefinition {
    let in_graveyard = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::class(ADVANCED_RECONSTRUCTION, "Advanced Reconstruction", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(in_graveyard()),
                        filter: in_graveyard(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("At the beginning of your first main phase, mill a card, then exile a card from your graveyard at random. You may play the exiled card this turn."),
        )
        .class_level(
            2,
            "{1}{R}",
            vec![
                Ability::triggered(cards_leave_your_graveyard(), vec![], damage_each_opponent(2))
                    .with_text("Whenever one or more cards leave your graveyard, this Class deals 2 damage to each opponent."),
            ],
        )
        .class_level(
            3,
            "{1}{R}",
            vec![Ability::Static(StaticAbility::CostReduction {
                spells: ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
                amount: 2,
                per: None,
            })],
        )
}
