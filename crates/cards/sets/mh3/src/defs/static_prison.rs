use crate::helpers::*;
use crate::ids::STATIC_PRISON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Static Prison: When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield. You get {E}{E} (two energy counters).
// At the beginning of your first main phase, sacrifice this enchantment unless you pay {E}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STATIC_PRISON, "Static Prison", "{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::seq(vec![
                    // Rule 610.3.
                    Effect::Exile {
                        what: Objects::Target(0),
                        until_source_leaves: true,
                    },
                    Effect::energy(PlayerRef::Controller, 2),
                ]),
            )
            .with_text("When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield. You get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 505.1a: the precombat main phase is the first.
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(1),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your first main phase, sacrifice this enchantment unless you pay {E}."),
        )
}
