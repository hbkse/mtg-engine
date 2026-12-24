use crate::helpers::*;
use crate::ids::LICHS_RELIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lich's Relic: When this Equipment enters, you may pay {2}. When you do, for each opponent, destroy up to one target creature or planeswalker that player controls. Equipped creature gets +2/+1. Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LICHS_RELIC, "Lich's Relic", "{B}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger. Each target is
                // controlled by a different opponent.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        creature_or_planeswalker().opponent_controls(),
                    )
                    .optional()],
                    effect: Box::new(Effect::Destroy(Objects::EachTarget)),
                })),
                otherwise: None,
            })
            .with_text("When this Equipment enters, you may pay {2}. When you do, for each opponent, destroy up to one target creature or planeswalker that player controls."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
