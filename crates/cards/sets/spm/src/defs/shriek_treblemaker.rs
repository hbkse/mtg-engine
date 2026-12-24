use crate::ids::SHRIEK_TREBLEMAKER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Shriek, Treblemaker: At the beginning of your first main phase, you may discard a card. When you do, target creature can't block this turn.
// Sonic Blast — Whenever a creature an opponent controls dies, Shriek deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIEK_TREBLEMAKER,
        "Shriek, Treblemaker",
        "{2}{B/R}",
        &["Mutant", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 505.1a: the precombat main phase is the first.
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            // Rule 603.12: the target is chosen when the reflexive ability
            // triggers, after the discard.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::restrict(Objects::Target(0), Restriction::CantBlock)),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your first main phase, you may discard a card. When you do, target creature can't block this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Sonic Blast — Whenever a creature an opponent controls dies, Shriek deals 1 damage to that player."),
    )
}
