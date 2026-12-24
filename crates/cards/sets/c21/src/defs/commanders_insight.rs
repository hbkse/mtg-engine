use crate::helpers::*;
use crate::ids::COMMANDERS_INSIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::*;

// Commander's Insight: Target player draws X cards plus an additional card for each time they've cast a commander from the command zone this game.
pub fn card() -> CardDefinition {
    let times_they_cast_a_commander = Amount::CountEvents {
        event: EventFilter::cast(Who::Any, ObjectFilter::spell().commander())
            .with(EventPredicate::PlayerIs(PlayerRef::Target(0)))
            .from(FilterZone::Command),
        window: Window::ThisGame,
    };
    CardDefinition::instant(COMMANDERS_INSIGHT, "Commander's Insight", "{X}{U}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Minus(
                Box::new(Amount::X),
                Box::new(Amount::Scaled(Box::new(times_they_cast_a_commander), -1)),
            ),
        },
    )
}
