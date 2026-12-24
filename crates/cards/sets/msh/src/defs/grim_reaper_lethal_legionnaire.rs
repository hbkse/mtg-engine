use crate::helpers::*;
use crate::ids::GRIM_REAPER_LETHAL_LEGIONNAIRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Grim Reaper, Lethal Legionnaire: Whenever Grim Reaper attacks, you may pay {3}{B}. When you do, return target creature card from your graveyard to the battlefield tapped and attacking with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_REAPER_LETHAL_LEGIONNAIRE,
        "Grim Reaper, Lethal Legionnaire",
        "{3}{B}",
        &["Human", "Villain"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{B}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its target chosen as it
                // goes on the stack.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    effect: Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                        }.named("entered"),
                        // Rule 508.4: it enters attacking, never "attacked".
                        Effect::PutIntoCombatAttacking(Objects::named("entered")),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Grim Reaper attacks, you may pay {3}{B}. When you do, return target creature card from your graveyard to the battlefield tapped and attacking with a finality counter on it."),
    )
}
