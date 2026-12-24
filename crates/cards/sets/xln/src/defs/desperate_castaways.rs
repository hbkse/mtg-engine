use crate::helpers::*;
use crate::ids::DESPERATE_CASTAWAYS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Desperate Castaways: This creature can't attack unless you control an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESPERATE_CASTAWAYS,
        "Desperate Castaways",
        "{1}{B}",
        &["Human", "Pirate"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
