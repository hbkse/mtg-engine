use crate::helpers::*;
use crate::ids::DARING_THIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Daring Thief: Inspired — Whenever this creature becomes untapped, you may exchange control of target nonland permanent you control and target permanent an opponent controls that shares a card type with it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_THIEF,
        "Daring Thief",
        "{2}{U}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![
                TargetSpec::object(nonland_permanent().you_control()),
                TargetSpec::object(ObjectFilter::permanent().opponent_controls().shares(
                    SharedQuality::CardType,
                    ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                )),
            ],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may exchange control of target nonland permanent you control and target permanent an opponent controls that shares a card type with it."),
    )
}
