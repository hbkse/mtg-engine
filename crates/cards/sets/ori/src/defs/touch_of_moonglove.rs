use crate::helpers::*;
use crate::ids::TOUCH_OF_MOONGLOVE;
use mtg_engine_core::ability::{Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Touch of Moonglove: Target creature you control gets +1/+0 and gains deathtouch until end of turn. Whenever a creature dealt damage by that creature dies this turn, its controller loses 2 life. (Any amount of damage a creature with deathtouch deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    let that_creature = ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0));
    CardDefinition::instant(TOUCH_OF_MOONGLOVE, "Touch of Moonglove", "{B}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            // Rule 603.7c.
            Effect::Delayed {
                at: DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                    ObjectFilter::creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt).source(that_creature),
                        EventRole::Object,
                    ),
                ))),
                effect: Box::new(lose(2, PlayerRef::ControllerOf(That::Triggering))),
                targets: vec![],
                this_turn: true,
            },
        ]),
    )
}
