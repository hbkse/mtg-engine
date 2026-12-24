use crate::helpers::*;
use crate::ids::SPEED_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Speed, Young Avenger: Haste
// Whenever you cast a noncreature spell, you may pay {1}. When you do, target creature with haste can't be blocked this turn except by creatures with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEED_YOUNG_AVENGER,
        "Speed, Young Avenger",
        "{1}{R}",
        &["Mutant", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its target chosen as it
                // goes on the stack.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::creature().with_keyword(Haste),
                    )],
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantBeBlockedBy(
                            ObjectFilter::creature().without_keyword(Haste),
                        ),
                    )),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {1}. When you do, target creature with haste can't be blocked this turn except by creatures with haste."),
    )
}
