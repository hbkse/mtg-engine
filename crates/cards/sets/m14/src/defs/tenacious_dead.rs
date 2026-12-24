use crate::helpers::*;
use crate::ids::TENACIOUS_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Tenacious Dead: When this creature dies, you may pay {1}{B}. If you do, return it to the battlefield tapped under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENACIOUS_DEAD,
        "Tenacious Dead",
        "{B}",
        &["Skeleton", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{1}{B}"),
                life: 0,
            },
            then: Some(Box::new(Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            })),
            otherwise: None,
        })
        .with_text("When this creature dies, you may pay {1}{B}. If you do, return it to the battlefield tapped under its owner's control."),
    )
}
