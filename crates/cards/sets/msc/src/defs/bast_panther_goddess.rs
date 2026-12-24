use crate::helpers::*;
use crate::ids::BAST_PANTHER_GODDESS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bast, Panther Goddess: Reach, trample, indestructible
// Bast can't attack or block unless you control three or more creatures.
// Whenever you attack, target attacking creature gets +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    let x = count(creatures_you_control());
    CardDefinition::creature(
        BAST_PANTHER_GODDESS,
        "Bast, Panther Goddess",
        "{2}{G}{W}",
        &["Cat", "God"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Trample, Keyword::Indestructible])
    .with_ability(self_static(
        Condition::Not(Box::new(control_at_least(ObjectFilter::creature(), 3))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::Pump {
                what: Objects::Target(0),
                power: x.clone(),
                toughness: x,
            },
        )
        .with_text("Whenever you attack, target attacking creature gets +X/+X until end of turn, where X is the number of creatures you control."),
    )
}
