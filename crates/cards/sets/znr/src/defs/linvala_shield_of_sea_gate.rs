use crate::helpers::*;
use crate::ids::LINVALA_SHIELD_OF_SEA_GATE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Linvala, Shield of Sea Gate: Flying
// At the beginning of combat on your turn, if you have a full party, choose target nonland permanent an opponent controls. Until your next turn, it can't attack or block, and its activated abilities can't be activated.
// Sacrifice Linvala: Choose hexproof or indestructible. Creatures you control gain that ability until end of turn.
pub fn card() -> CardDefinition {
    let team = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(
        LINVALA_SHIELD_OF_SEA_GATE,
        "Linvala, Shield of Sea Gate",
        "{1}{W}{U}",
        &["Angel", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            full_party(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::abilities_cant_be_activated(),
                ),
            ]))),
        )
        .with_text("At the beginning of combat on your turn, if you have a full party, choose target nonland permanent an opponent controls. Until your next turn, it can't attack or block, and its activated abilities can't be activated."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(team(), Keyword::Hexproof),
                Effect::gain_keyword(team(), Keyword::Indestructible),
            ]),
        )
        .with_text("Sacrifice Linvala: Choose hexproof or indestructible. Creatures you control gain that ability until end of turn."),
    )
}
