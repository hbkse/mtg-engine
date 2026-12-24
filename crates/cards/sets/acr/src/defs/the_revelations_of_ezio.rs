use crate::helpers::*;
use crate::ids::THE_REVELATIONS_OF_EZIO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// The Revelations of Ezio: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target tapped creature an opponent controls.
// II — Whenever an Assassin you control attacks this turn, put a +1/+1 counter on it.
// III — Return target Assassin creature card from your graveyard to the battlefield with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_REVELATIONS_OF_EZIO, "The Revelations of Ezio", "{2}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::creature().tapped(true).opponent_controls(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy target tapped creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 603.7b: a delayed trigger lasting this turn.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(
                        ObjectFilter::permanent()
                            .subtype("Assassin")
                            .you_control(),
                    ))),
                    plus_counter(Objects::Triggering),
                ),
            )
            .with_text("II — Whenever an Assassin you control attacks this turn, put a +1/+1 counter on it."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().subtype("Assassin"),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                },
            )
            .with_text("III — Return target Assassin creature card from your graveyard to the battlefield with an additional +1/+1 counter on it."),
        )
}
