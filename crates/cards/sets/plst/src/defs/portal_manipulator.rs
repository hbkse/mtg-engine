use crate::helpers::*;
use crate::ids::PORTAL_MANIPULATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Portal Manipulator: Flash
// When this creature enters during the declare attackers step, choose target player and any number of target attacking creatures their opponents control. Those creatures are now attacking that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PORTAL_MANIPULATOR,
        "Portal Manipulator",
        "{2}{W/U}{W/U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::During {
                trigger: Box::new(Trigger::this_enters()),
                step: Step::DeclareAttackers,
                yours: false,
            },
            vec![
                TargetSpec::player(),
                // Two players: those the target player doesn't control.
                TargetSpec::object(ObjectFilter::creature().attacking().with(Predicate::Not(
                    Box::new(Predicate::Controller(ControllerFilter::TargetPlayer(0))),
                )))
                .any_number(),
            ],
            // Rule 508.7: whatever they could be declared to attack.
            Effect::NowAttackingPlayer {
                what: Objects::EachTarget,
                player: PlayerRef::Target(0),
            },
        )
        .with_text("When this creature enters during the declare attackers step, choose target player and any number of target attacking creatures their opponents control. Those creatures are now attacking that player."),
    )
}
