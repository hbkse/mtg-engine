use crate::helpers::*;
use crate::ids::THOUSAND_MOONS_CRACKSHOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Thousand Moons Crackshot: Whenever this creature attacks, you may pay {2}{W}. When you do, tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUSAND_MOONS_CRACKSHOT,
        "Thousand Moons Crackshot",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{2}{W}"),
                life: 0,
            },
            // Rule 603.12: "when you do".
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature()],
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            })),
            otherwise: None,
        })
        .with_text(
            "Whenever this creature attacks, you may pay {2}{W}. When you do, tap target creature.",
        ),
    )
}
