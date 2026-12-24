use crate::ids::CHEKOV_AND_MCCOY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Chekov and McCoy: Whenever you put one or more +1/+1 counters on Chekov and McCoy, you may draw that many cards. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHEKOV_AND_MCCOY,
        "Chekov and McCoy",
        "{3}{G}{U}",
        &["Human", "Pilot", "Doctor"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.2h: once it has drawn this turn, it doesn't trigger again.
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::You,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever you put one or more +1/+1 counters on Chekov and McCoy, you may draw that many cards. Do this only once each turn."),
    )
}
