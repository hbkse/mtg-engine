use crate::helpers::*;
use crate::ids::SENSATIONAL_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sensational Spider-Man: Whenever Sensational Spider-Man attacks, tap target creature defending player controls and put a stun counter on it. Then you may remove up to three stun counters from among all permanents. Draw cards equal to the number of stun counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENSATIONAL_SPIDER_MAN,
        "Sensational Spider-Man",
        "{1}{W}{U}",
        &["Spider", "Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::seq(vec![
                tap_and_stun(Objects::Target(0)),
                Effect::remove_up_to_counters_from_among(
                    Objects::Matching(ObjectFilter::permanent()),
                    stun(),
                    3,
                )
                .named("removed"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("removed"),
                },
            ]),
        )
        .with_text("Whenever Sensational Spider-Man attacks, tap target creature defending player controls and put a stun counter on it. Then you may remove up to three stun counters from among all permanents. Draw cards equal to the number of stun counters removed this way."),
    )
}
