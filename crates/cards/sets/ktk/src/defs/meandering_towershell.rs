use crate::ids::MEANDERING_TOWERSHELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::turn::*;

// Meandering Towershell: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Whenever this creature attacks, exile it. Return it to the battlefield under your control tapped and attacking at the beginning of the declare attackers step on your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEANDERING_TOWERSHELL, "Meandering Towershell", "{3}{G}{G}", &["Turtle"], 5, 9)
        .with_keywords(&[Keyword::Islandwalk])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // Rules 603.7a, 508.4: put onto the battlefield attacking,
                    // never declared as an attacker.
                    Effect::delayed(
                        DelayedAt::StepOfYourNextTurn(Step::DeclareAttackers),
                        Effect::seq(vec![
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: false,
                                tapped: true,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            }.named("entered"),
                            Effect::PutIntoCombatAttacking(Objects::named("entered")),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever this creature attacks, exile it. Return it to the battlefield under your control tapped and attacking at the beginning of the declare attackers step on your next turn."),
        )
}
