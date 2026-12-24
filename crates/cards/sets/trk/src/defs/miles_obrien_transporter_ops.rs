use crate::helpers::*;
use crate::ids::MILES_OBRIEN_TRANSPORTER_OPS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Miles O'Brien, Transporter Ops: When Miles O'Brien enters, return up to one other target creature or artifact you control to its owner's hand.
// At the beginning of each end step, if a permanent was returned to your hand from the battlefield this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MILES_OBRIEN_TRANSPORTER_OPS,
        "Miles O'Brien, Transporter Ops",
        "{2}{W}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().you_control().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Miles O'Brien enters, return up to one other target creature or artifact you control to its owner's hand."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause; rule 400.3: "your hand" is
        // a permanent you own, judged as it last existed (603.10a).
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .object(ObjectFilter::permanent().you_own())
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of each end step, if a permanent was returned to your hand from the battlefield this turn, draw a card."),
    )
}
