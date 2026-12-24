use crate::helpers::*;
use crate::ids::MERRY_BARDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Merry Bards: When this creature enters, you may pay {1}. When you do, create a Young Hero Role token attached to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MERRY_BARDS, "Merry Bards", "{2}{R}", &["Human", "Bard"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 603.12: a reflexive trigger, its target chosen as it's
                // put on the stack.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creatures_you_control())],
                        effect: Box::new(create_role(token_ids::YOUNG_HERO, Objects::Target(0))),
                    })),
                    otherwise: None,
                },
            )
            .with_text("When this creature enters, you may pay {1}. When you do, create a Young Hero Role token attached to target creature you control."),
        )
}
