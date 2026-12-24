use crate::helpers::*;
use crate::ids::AGRUS_KOS_ETERNAL_SOLDIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Agrus Kos, Eternal Soldier: Vigilance
// Whenever Agrus Kos becomes the target of an ability that targets only it, you may pay {1}{R/W}. If you do, copy that ability for each other creature you control that ability could target. Each copy targets a different one of those creatures. ({R/W} can be paid with either {R} or {W}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGRUS_KOS_ETERNAL_SOLDIER,
        "Agrus Kos, Eternal Soldier",
        "{3}{W}",
        &["Spirit", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            // Rule 115.9c: "targets only it", whoever controls the ability.
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::TargetsOnlyIt)
                    .with(EventPredicate::TargetedByAbility(true)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{R/W}"),
                    life: 0,
                },
                // Rule 707.10d: one copy for each of them it could target.
                then: Some(Box::new(
                    Effect::copy_ability_for_each_other_target(Objects::Triggering)
                        .among(creatures_you_control().other()),
                )),
                otherwise: None,
            },
        )
        .with_text("Whenever Agrus Kos becomes the target of an ability that targets only it, you may pay {1}{R/W}. If you do, copy that ability for each other creature you control that ability could target. Each copy targets a different one of those creatures."),
    )
}
