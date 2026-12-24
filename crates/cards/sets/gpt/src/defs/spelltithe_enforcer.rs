use crate::helpers::*;
use crate::ids::SPELLTITHE_ENFORCER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Spelltithe Enforcer: Whenever an opponent casts a spell, that player sacrifices a permanent of their choice unless they pay {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLTITHE_ENFORCER,
        "Spelltithe Enforcer",
        "{3}{W}{W}",
        &["Elephant", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            // Its controller is the caster.
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::Triggering),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::PlayerSacrifices {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    filter: ObjectFilter::permanent(),
                    count: Amount::Fixed(1),
                })),
            },
        )
        .with_text("Whenever an opponent casts a spell, that player sacrifices a permanent of their choice unless they pay {1}."),
    )
}
