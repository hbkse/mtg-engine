use crate::helpers::*;
use crate::ids::DEATH_KISS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Death Kiss: Whenever a creature an opponent controls attacks one of your opponents, double its power until end of turn.
// {X}{X}{R}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, goad up to X target creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEATH_KISS, "Death Kiss", "{5}{R}", &["Beholder"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::attacks(
                    opponents_creature().attacking_player(ControllerFilter::Opponent),
                ),
                vec![],
                Effect::double_power(Objects::Triggering),
            )
            .with_text("Whenever a creature an opponent controls attacks one of your opponents, double its power until end of turn."),
        )
        .with_ability(Ability::monstrosity_x("{X}{X}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                // Rule 701.37c: X is the monstrosity's X.
                vec![TargetSpec::object(opponents_creature()).up_to(Amount::EventAmount)],
                Effect::goad(Objects::EachTarget),
            )
            .with_text("When this creature becomes monstrous, goad up to X target creatures your opponents control."),
        )
}
