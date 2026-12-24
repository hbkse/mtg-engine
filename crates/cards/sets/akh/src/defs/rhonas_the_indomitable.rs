use crate::helpers::*;
use crate::ids::RHONAS_THE_INDOMITABLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rhonas the Indomitable: Deathtouch, indestructible
// Rhonas can't attack or block unless you control another creature with power 4 or greater.
// {2}{G}: Another target creature gets +2/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHONAS_THE_INDOMITABLE,
        "Rhonas the Indomitable",
        "{2}{G}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Indestructible])
    .with_ability(self_static(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::creature().other().min_power(4).you_control(),
            1,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text(
            "{2}{G}: Another target creature gets +2/+0 and gains trample until end of turn.",
        ),
    )
}
