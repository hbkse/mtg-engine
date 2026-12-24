use crate::helpers::*;
use crate::ids::NOCTIS_HEIR_APPARENT;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Noctis, Heir Apparent: Whenever a creature you control enters during combat, you may attach target Equipment you control to target creature you control.
// Warp-Strike — {3}: Exile Noctis. Return it to the battlefield under its owner's control tapped and attacking at the beginning of that player's next declare attackers step. It can't be blocked that combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOCTIS_HEIR_APPARENT, "Noctis, Heir Apparent", "{W}{U}{B}", &["Human", "Noble"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                // Rule 603.2: "during combat" is part of the trigger event.
                Trigger::While {
                    trigger: Box::new(Trigger::enters(creatures_you_control())),
                    condition: Condition::DuringCombat {
                        before_blockers: false,
                    },
                },
                vec![
                    TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control()),
                    TargetSpec::creature().you_control().separate_word(),
                ],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::Target(0),
                        to: Objects::Target(1),
                    }),
                },
            )
            .with_text("Whenever a creature you control enters during combat, you may attach target Equipment you control to target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::seq(vec![
                    // Noctis itself, not a card it became by then (400.7).
                    Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                    // Rules 603.7a, 508.4: its owner's next declare
                    // attackers step, this turn's if it's still to come; it
                    // was never declared as an attacker.
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::step_begins_of(
                            Step::DeclareAttackers,
                            PlayerRef::OwnerOfThis,
                        ))),
                        Effect::seq(vec![
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: true,
                                counters: vec![],
                            }
                            .named("entered"),
                            Effect::PutIntoCombatAttacking(Objects::named("entered")),
                            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                                Objects::named("entered"),
                                Restriction::CantBeBlocked,
                            ))),
                        ]),
                    ),
                ]),
            )
            .with_text("Warp-Strike — {3}: Exile Noctis. Return it to the battlefield under its owner's control tapped and attacking at the beginning of that player's next declare attackers step. It can't be blocked that combat."),
        )
}
