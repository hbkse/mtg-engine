use crate::helpers::*;
use crate::ids::FIGHT_FOR_THE_THRONE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Fight for the Throne: Put a +1/+1 counter on target creature you control. Then it fights target creature an opponent controls. When the creature an opponent controls dies this turn, if you control your commander, you become the monarch.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commander" is a commander you own.
    let commander = || {
        you_control_one(
            ObjectFilter::permanent()
                .commander()
                .owned_by(ControllerFilter::You),
        )
    };
    CardDefinition::instant(FIGHT_FOR_THE_THRONE, "Fight for the Throne", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()).separate_word(),
        ],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 1),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
            // Rule 603.4: checked as it dies and as the ability resolves.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::While {
                    trigger: Box::new(Trigger::dies(
                        ObjectFilter::permanent().with(Predicate::IsTarget(1)),
                    )),
                    condition: commander(),
                })),
                Effect::when(commander(), Effect::become_monarch(PlayerRef::Controller)),
            ),
        ]),
    )
}
