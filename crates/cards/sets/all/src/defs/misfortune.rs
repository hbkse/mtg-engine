use crate::helpers::*;
use crate::ids::MISFORTUNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Misfortune: An opponent chooses one —
// • You put a +1/+1 counter on each creature you control and gain 4 life.
// • You put a -1/-1 counter on each creature that player controls and Misfortune deals 4 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MISFORTUNE, "Misfortune", "{1}{B}{R}{G}")
        .modal(vec![
            (
                vec![],
                Effect::seq(vec![
                    plus_one(Objects::Matching(creatures_you_control()), 1),
                    Effect::gain_life(4),
                ]),
            ),
            (
                vec![],
                Effect::seq(vec![
                    put_counters(
                        Objects::Matching(
                            ObjectFilter::creature().controlled_by(ControllerFilter::Opponent),
                        ),
                        CounterKind::MinusOneMinusOne,
                        1,
                    ),
                    Effect::damage(4, DamageTo::Players(PlayerRef::EachOpponent)),
                ]),
            ),
        ])
        .modes_chosen_by_opponent()
}
