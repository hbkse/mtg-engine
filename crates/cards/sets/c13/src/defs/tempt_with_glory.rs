use crate::helpers::*;
use crate::ids::TEMPT_WITH_GLORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tempt with Glory: Tempting offer — Put a +1/+1 counter on each creature you control. Each opponent may put a +1/+1 counter on each creature they control. For each opponent who does, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    let counters =
        |on: ObjectFilter| put_counters(Objects::Matching(on), CounterKind::PlusOnePlusOne, 1);
    let theirs = || ObjectFilter::creature().controlled_by_that_player();
    CardDefinition::sorcery(TEMPT_WITH_GLORY, "Tempt with Glory", "{5}{W}").spell(
        vec![],
        Effect::seq(vec![
            counters(creatures_you_control()),
            // Two players: the one opponent who may, then you if they do.
            // Rule 608.2d: with no creature, they can't choose to.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(theirs()),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::performed_by(PlayerRef::ThatPlayer, counters(theirs())),
                            counters(creatures_you_control()),
                        ])),
                    },
                )),
            },
        ]),
    )
}
