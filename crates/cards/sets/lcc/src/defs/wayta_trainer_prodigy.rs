use crate::helpers::*;
use crate::ids::WAYTA_TRAINER_PRODIGY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wayta, Trainer Prodigy: Haste
// {2}{G}, {T}: Target creature you control fights another target creature. This ability costs {2} less to activate if it targets two creatures you control.
// If a creature you control being dealt damage causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYTA_TRAINER_PRODIGY,
        "Wayta, Trainer Prodigy",
        "{R}{G}{W}",
        &["Human", "Warrior"],
        1,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // The first target is always a creature you control.
            costs_less: Some(Amount::IfElse {
                condition: Box::new(Condition::Matches {
                    what: Objects::Target(1),
                    filter: creatures_you_control(),
                }),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{2}{G}"), Cost::Tap],
                vec![TargetSpec::creature().you_control(), TargetSpec::creature()],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
        })
        .with_text("{2}{G}, {T}: Target creature you control fights another target creature. This ability costs {2} less to activate if it targets two creatures you control."),
    )
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::new(EventKind::DamageDealt).object(creatures_you_control()),
        ),
    ))
}
