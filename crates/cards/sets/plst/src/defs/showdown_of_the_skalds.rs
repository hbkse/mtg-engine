use crate::helpers::*;
use crate::ids::SHOWDOWN_OF_THE_SKALDS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Showdown of the Skalds: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile the top four cards of your library. Until the end of your next turn, you may play those cards.
// II, III — Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SHOWDOWN_OF_THE_SKALDS, "Showdown of the Skalds", "{2}{R}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                may_play_top(4, None, PlayUntil::EndOfYourNextTurn),
            )
            .with_text("I — Exile the top four cards of your library. Until the end of your next turn, you may play those cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::delayed_targeting(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                        Who::You,
                        ObjectFilter::spell(),
                    ))),
                    vec![TargetSpec::object(creatures_you_control())],
                    plus_one_counter_on(Objects::Target(0)),
                ),
            )
            .with_text("II, III — Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control."),
        )
}
