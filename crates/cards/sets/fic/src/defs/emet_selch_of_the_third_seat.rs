use crate::helpers::*;
use crate::ids::EMET_SELCH_OF_THE_THIRD_SEAT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Emet-Selch of the Third Seat: Spells you cast from your graveyard cost {2} less to cast.
// Whenever one or more opponents lose life, you may cast target instant or sorcery card from your graveyard. If that spell would be put into your graveyard, exile it instead. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMET_SELCH_OF_THE_THIRD_SEAT, "Emet-Selch of the Third Seat", "{2}{U}{B}", &["Elder", "Wizard"], 3, 4)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .cast_from(FilterZone::Graveyard)
                .you_own(),
            amount: 2,
            per: None,
        }))
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: once for life lost at the same time.
                Trigger::OneOrMore(EventFilter::life_lost(Who::Opponent)),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                // Rule 608.2g: cast as this resolves, paying its costs.
                Effect::seq(vec![
                    Effect::cast_any_number(Objects::Target(0), false)
                        .cast_up_to(1)
                        .exiled_instead_of_graveyard(),
                    // Rule 603.2h: used up for the turn only if it was cast.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: Objects::CastThisWay,
                                what: Aggregate::Count,
                            },
                            n: 1,
                        },
                        Effect::DoneOnceThisTurn,
                    ),
                ]),
            )
            .do_only_once_each_turn()
            .with_text("Whenever one or more opponents lose life, you may cast target instant or sorcery card from your graveyard. If that spell would be put into your graveyard, exile it instead. Do this only once each turn."),
        )
}
