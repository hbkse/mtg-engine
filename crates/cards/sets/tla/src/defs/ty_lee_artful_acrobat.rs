use crate::helpers::*;
use crate::ids::TY_LEE_ARTFUL_ACROBAT;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Ty Lee, Artful Acrobat: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever Ty Lee attacks, you may pay {1}. When you do, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TY_LEE_ARTFUL_ACROBAT,
        "Ty Lee, Artful Acrobat",
        "{2}{R}",
        &["Human", "Performer"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 603.12: the target is chosen when the reflexive
            // ability triggers, after paying.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::restrict(Objects::Target(0), Restriction::CantBlock)),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Ty Lee attacks, you may pay {1}. When you do, target creature can't block this turn."),
    )
}
