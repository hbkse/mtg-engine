use crate::helpers::*;
use crate::ids::KROS_DEFENSE_CONTRACTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Kros, Defense Contractor: At the beginning of your upkeep, put a shield counter on target creature an opponent controls. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever you put one or more counters on a creature you don't control, tap that creature and goad it. It gains trample until your next turn. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KROS_DEFENSE_CONTRACTOR, "Kros, Defense Contractor", "{1}{G}{W}{U}", &["Cat", "Advisor"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(opponents_creature())],
                put_counters(Objects::Target(0), CounterKind::shield(), 1),
            )
            .with_text("At the beginning of your upkeep, put a shield counter on target creature an opponent controls."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::CountersPut).object(opponents_creature()).by(Who::You),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::Tap(Objects::Triggering),
                    Effect::goad(Objects::Triggering),
                    Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(Objects::Triggering, Keyword::Trample))),
                ]),
            )
            .with_text("Whenever you put one or more counters on a creature you don't control, tap that creature and goad it. It gains trample until your next turn."),
        )
}
