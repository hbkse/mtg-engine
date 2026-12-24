use crate::helpers::{artifact_or_creature, stun};
use crate::ids::VENGEFUL_VILLAGERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Vengeful Villagers: Whenever this creature attacks, choose target creature an opponent controls. Tap it, then you may sacrifice an artifact or creature. If you do, put a stun counter on the chosen creature. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_VILLAGERS,
        "Vengeful Villagers",
        "{3}{W}",
        &["Human", "Citizen"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: artifact_or_creature().you_control(),
                    },
                    then: Some(Box::new(Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: stun(),
                        count: Amount::Fixed(1),
                    })),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Whenever this creature attacks, choose target creature an opponent controls. Tap it, then you may sacrifice an artifact or creature. If you do, put a stun counter on the chosen creature."),
    )
}
