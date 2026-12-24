use crate::helpers::*;
use crate::ids::ANCESTRAL_KATANA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ancestral Katana: Whenever a Samurai or Warrior you control attacks alone, you may pay {1}. When you do, attach this Equipment to it.
// Equipped creature gets +2/+1.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ANCESTRAL_KATANA, "Ancestral Katana", "{1}{W}", "{3}")
        .with_ability(
            // Rule 506.5: attacking alone.
            Ability::triggered(
                Trigger::attacks_alone(samurai_or_warrior_you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::Attach {
                            what: Objects::This,
                            to: Objects::Triggering,
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever a Samurai or Warrior you control attacks alone, you may pay {1}. When you do, attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
